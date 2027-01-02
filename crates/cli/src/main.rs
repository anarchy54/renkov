use renkov_core::{format_bytes, Options, Problem};
use std::io::{self, Read, Write};
use std::process::ExitCode;

const HELP: &str = "\
Renkov - formatter for Trino SQL

usage: renkov [options] [file]...

Without files, reads SQL from stdin and writes the result to stdout.
With files, writes the result to stdout unless --write or --check is given.
Statements that cannot be parsed are left as they are and reported on stderr
and in a comment above them.

  -w, --write                    change the files
  -c, --check                    exit with 1 if a file is not formatted
  -q, --quiet                    do not report statements that were left as they are
      --line-width N             default 80
      --indent-width N           default 4
      --use-tabs true|false      default false
      --keyword-case CASE        upper (default), lower or preserve
      --type-case CASE           upper (default), lower or preserve
      --function-case CASE       upper, lower (default) or preserve
      --comma-style STYLE        trailing (default) or leading
      --on-style STYLE           break long joins after ON: trailing (default), or in
                                 front of it: leading
      --then-style STYLE         THEN of long branches of CASE on the next line, one
                                 level deeper: indented (default), or below WHEN:
                                 aligned; or after the condition: trailing

These take true or false:

      --break-with              put CTEs and functions below WITH, default true
      --break-select            always put the columns below SELECT, default true
      --break-from              always put the tables below FROM, default true
      --break-on                always break at ON, default false
      --break-where             always put the condition below WHERE and HAVING,
                                default true
      --break-conditions        one condition of WHERE, HAVING and ON per line, even
                                if all fit on one, default true
      --break-group-by          always put the items below GROUP BY and ORDER BY,
                                default false
      --break-subqueries        break simple subqueries that fit on one line,
                                default true
      --break-values            always put the rows below VALUES, one per line,
                                default true
      --break-case              always put CASE .. END on several lines, default
                                true
      --break-when              put AND and OR conditions of WHEN, IF and so on that
                                do not fit on one line below it, default true
      --break-then              always break at THEN of CASE expressions, default false
      --break-all-then          break at every THEN of a CASE expression if one branch
                                does not fit on one line, default true
      --break-closing-then      also break at THEN after a condition that ends with
                                a ) on a line of its own, default false
      --break-parentheses       put conditions in parentheses that do not fit on one
                                line on lines of their own, default true
      --break-lists             one value per line in lists like IN (1, 2) that do
                                not fit on one line, instead of filling lines,
                                default true
      --break-arguments         one argument per line in calls that do not fit,
                                without trying a line of all, default false
      --break-alias             move an alias that does not fit to the next line,
                                default true
      --break-operators         one operand per line in calculations with +, - or ||
                                that do not fit on one line, default true
      --break-set               always put the items below SET, WITH SESSION,
                                WINDOW, MEASURES, SUBSET and DEFINE, default true
      --break-columns           one column of CREATE TABLE per line, default true
      --break-properties        one property of WITH (a = 1) per line, default true
      --break-table-functions   always break MATCH_RECOGNIZE, PIVOT, JSON_TABLE and
                                NEAREST, default true
      --break-functions         put RETURNS, RETURN and so on of functions on lines
                                of their own, default true
      --break-merge             always put DELETE of MERGE below THEN, default true
      --break-return            put values that do not fit below RETURN, default true
      --indent-functions        indent what follows FUNCTION, default true
      --full-type-names         write INTEGER, DOUBLE and ARRAY(..) for INT, DOUBLE
                                PRECISION and ARRAY<..>, default true
      --add-as                  write AS in front of every alias, default true
      --standard-operators      write <> for !=, default true
      --add-semicolon           write a missing semicolon at the end of a statement,
                                default true for files and false for stdin, which
                                can be a part of a script
      --add-error-comments      write a comment with the line, the column and the error
                                above statements that cannot be parsed, default true

      --licenses
  -V, --version
  -h, --help
";

const LICENSES: &str =
    concat!(include_str!("../../../LICENSE"), "\n", include_str!("../../../THIRD-PARTY-NOTICES.txt"));

const BOM: &[u8] = b"\xef\xbb\xbf";

struct Args {
    files: Vec<String>,
    write: bool,
    check: bool,
    quiet: bool,
    options: Options,
}

fn parse_args() -> Result<Option<Args>, String> {
    let mut a = Args { files: Vec::new(), write: false, check: false, quiet: false, options: Options::default() };
    let mut semicolon = None;
    let mut args = std::env::args_os().skip(1).map(|s| s.to_string_lossy().into_owned());
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-w" | "--write" => a.write = true,
            "-c" | "--check" => a.check = true,
            "-q" | "--quiet" => a.quiet = true,
            "-h" | "--help" => {
                print!("{HELP}");
                return Ok(None);
            }
            "--licenses" => {
                print!("{LICENSES}");
                return Ok(None);
            }
            "-V" | "--version" => {
                println!("renkov {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "-" => {}
            _ => match arg.strip_prefix("--") {
                Some(option) => {
                    let (name, value) = match option.split_once('=') {
                        Some((n, v)) => (n.to_owned(), v.to_owned()),
                        None => {
                            let value = args.next().ok_or_else(|| format!("missing value for '{arg}'"))?;
                            (option.to_owned(), value)
                        }
                    };
                    a.options.set(&name, &value)?;
                    if name == "add-semicolon" {
                        semicolon = Some(a.options.add_semicolon);
                    }
                }
                None if arg.starts_with('-') => return Err(format!("unknown option '{arg}'")),
                None => a.files.push(arg),
            },
        }
    }
    a.options.add_semicolon = semicolon.unwrap_or(!a.files.is_empty());
    if a.write && a.files.is_empty() {
        return Err("--write needs a file".to_owned());
    }
    Ok(Some(a))
}

fn format(text: &[u8], options: &Options) -> (Vec<u8>, Vec<Problem>) {
    match text.strip_prefix(BOM) {
        Some(rest) => {
            let (out, problems) = format_bytes(rest, None, options);
            ([BOM, &out].concat(), problems)
        }
        None => format_bytes(text, None, options),
    }
}

fn run() -> Result<ExitCode, String> {
    let Some(args) = parse_args()? else {
        return Ok(ExitCode::SUCCESS);
    };
    let from_stdin = args.files.is_empty();
    let names = if from_stdin { vec!["<stdin>".to_owned()] } else { args.files };
    let mut code = ExitCode::SUCCESS;
    for name in &names {
        let mut text = Vec::new();
        if from_stdin {
            io::stdin().lock().read_to_end(&mut text).map_err(|e| format!("{name}: {e}"))?;
        } else {
            text = std::fs::read(name).map_err(|e| format!("{name}: {e}"))?;
        }
        let (out, problems) = format(&text, &args.options);
        if !args.quiet {
            for p in problems {
                eprintln!("{name}:{}:{}: not formatted: {}", p.line, p.column, p.message);
            }
        }
        if args.check {
            if out != text {
                println!("{name}");
                code = ExitCode::FAILURE;
            }
        } else if args.write {
            if out != text {
                std::fs::write(name, out).map_err(|e| format!("{name}: {e}"))?;
            }
        } else {
            io::stdout().lock().write_all(&out).map_err(|e| e.to_string())?;
        }
    }
    Ok(code)
}

fn main() -> ExitCode {
    // Deeply nested SQL needs more stack than the main thread has on Windows.
    let worker = std::thread::Builder::new().stack_size(16 << 20).spawn(run);
    match worker.map(|w| w.join()) {
        Ok(Ok(Ok(code))) => code,
        Ok(Ok(Err(message))) => {
            eprintln!("renkov: {message}");
            ExitCode::from(2)
        }
        _ => ExitCode::from(2),
    }
}
