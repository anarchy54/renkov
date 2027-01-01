//! Formatter for Trino SQL.
//!
//! Every statement is formatted on its own. A statement that cannot be parsed is
//! left exactly as it was and reported, also in a comment above it, and so is a statement whose formatted text
//! would not consist of the same tokens and comments. Formatting can therefore
//! change white space and the case of keywords, add a missing `AS` in front of an
//! alias or semicolon behind a statement and write `INT` as `INTEGER`, but never change
//! the meaning.
//!
//! Comments can turn formatting off: `-- renkov: ignore` for the statement, clause,
//! column, condition and so on below it, `-- renkov: ignore-start` and
//! `-- renkov: ignore-end` for all text in between. `-- renkov: wrap ..` above
//! the first item sets the layout of a list, of the arguments of a call or of conditions.

#[cfg(test)]
mod tests;

mod keywords;
mod lexer;
mod parser;
mod printer;

use keywords::*;
use lexer::{Comment, Kind, Lexed, Token};
use printer::{Cmd, Printer, Source, Sub};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    Upper,
    Lower,
    Preserve,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommaStyle {
    Trailing,
    Leading,
}

/// Where a line ends if `JOIN a ON b` does not fit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BreakStyle {
    /// Behind `ON`.
    Trailing,
    /// In front of it.
    Leading,
}

/// The place of `THEN` if a branch of a `CASE` expression does not fit on one line.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThenStyle {
    /// On the next line, indented, with the value behind it.
    Indented,
    /// On the next line, below `WHEN`, with the value behind it.
    Aligned,
    /// Behind the condition, with the value indented on the next line.
    Trailing,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub line_width: u32,
    pub indent_width: u32,
    pub use_tabs: bool,
    pub keyword_case: Case,
    pub type_case: Case,
    pub function_case: Case,
    pub comma_style: CommaStyle,
    /// Never leave these clauses on one line, even if they are short.
    pub break_select: bool,
    pub break_from: bool,
    /// `WHERE` and `HAVING`.
    pub break_where: bool,
    pub break_case: bool,
    /// One value per line in lists like `IN (1, 2)` if they do not fit on one line;
    /// otherwise as many as fit.
    pub break_lists: bool,
    /// Put CTEs and functions below `WITH`.
    pub break_with: bool,
    /// Lay out subqueries like other queries. If off, simple ones stay on one line if they
    /// fit, whatever the options above say.
    pub break_subqueries: bool,
    /// Always put the rows below `VALUES`, one per line.
    pub break_values: bool,
    /// Always put the items of `GROUP BY` and `ORDER BY` below, one per line.
    pub break_group_by: bool,
    /// Every condition of `WHERE`, `HAVING` and `ON` on its own line.
    pub break_conditions: bool,
    /// Put conditions with `AND` or `OR` that do not fit below `WHEN`, `IF` and so on,
    /// instead of starting behind it.
    pub break_when: bool,
    /// Always break at `THEN` of `CASE` expressions, even if all fits on one line.
    pub break_then: bool,
    /// Break at every `THEN` of a `CASE` expression if one branch does not fit on one line.
    pub break_all_then: bool,
    /// Also break at `THEN` behind a closing parenthesis on a line of its own.
    pub break_closing_then: bool,
    pub then_style: ThenStyle,
    pub on_style: BreakStyle,
    /// Put the value below `RETURN` if it does not fit, not only what is in its parentheses.
    pub break_return: bool,
    /// Break in front of every `+`, `-` and `||` of an expression that does not fit, or
    /// every `*` and `/`, instead of filling the lines.
    pub break_operators: bool,
    /// Always put `DELETE` of `MERGE` below `THEN`, like `UPDATE` and `INSERT`.
    pub break_merge: bool,
    /// Put conditions in parentheses that do not fit on lines of their own between them.
    pub break_parentheses: bool,
    /// Always break at `ON`, even if all fits on one line.
    pub break_on: bool,
    /// One argument per line in calls that do not fit, without trying a line of all, and
    /// the same for the clauses of `OVER (..)`.
    pub break_arguments: bool,
    /// Move an alias that does not fit to the next line, instead of breaking what is before.
    pub break_alias: bool,
    /// Always put items like `name = value` or `name AS definition` below their keyword:
    /// `SET`, `WITH SESSION`, `WINDOW`, `MEASURES`, `SUBSET` and `DEFINE`.
    pub break_set: bool,
    /// One column per line in `CREATE TABLE`.
    pub break_columns: bool,
    /// One property per line in `WITH (a = 1)`.
    pub break_properties: bool,
    /// Always break `MATCH_RECOGNIZE`, `PIVOT`, `JSON_TABLE` and `NEAREST`.
    pub break_table_functions: bool,
    /// Put `RETURNS`, `RETURN` and so on of functions on lines of their own.
    pub break_functions: bool,
    /// Indent what follows `FUNCTION name(..)`.
    pub indent_functions: bool,
    /// Write the usual names of types: `INTEGER`, `DOUBLE` and `ARRAY(..)` for `INT`,
    /// `DOUBLE PRECISION` and `ARRAY<..>`.
    pub full_type_names: bool,
    /// Write `<>` for `!=`, which is not in the SQL standard.
    pub standard_operators: bool,
    /// Write `AS` in front of every alias.
    pub add_as: bool,
    /// Write a semicolon behind statements without one. Texts with Jinja templates, as
    /// used by dbt, are left alone, because it does not belong there.
    pub add_semicolon: bool,
    /// Write a comment like `-- [renkov error] 2:15 unexpected ')'` above statements that
    /// cannot be formatted, but not into texts with Jinja templates. Old ones are always removed.
    pub add_error_comments: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            line_width: 80,
            indent_width: 4,
            use_tabs: false,
            keyword_case: Case::Upper,
            type_case: Case::Upper,
            function_case: Case::Lower,
            comma_style: CommaStyle::Trailing,
            break_select: true,
            break_from: true,
            break_where: true,
            break_case: true,
            break_lists: true,
            break_with: true,
            break_subqueries: true,
            break_values: true,
            break_group_by: false,
            break_conditions: true,
            break_when: true,
            break_then: false,
            break_all_then: true,
            break_closing_then: false,
            then_style: ThenStyle::Indented,
            on_style: BreakStyle::Trailing,
            break_return: true,
            break_operators: true,
            break_merge: true,
            break_parentheses: true,
            break_on: false,
            break_arguments: false,
            break_alias: true,
            break_set: true,
            break_columns: true,
            break_properties: true,
            break_table_functions: true,
            break_functions: true,
            indent_functions: true,
            full_type_names: true,
            standard_operators: true,
            add_as: true,
            add_semicolon: true,
            add_error_comments: true,
        }
    }
}

impl Options {
    /// Sets an option by its name, as used on the command line and in VS Code.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let bad = || format!("invalid value '{value}' for option '{name}'");
        let case = || match value {
            "upper" => Ok(Case::Upper),
            "lower" => Ok(Case::Lower),
            "preserve" => Ok(Case::Preserve),
            _ => Err(bad()),
        };
        let number = |range: Range<u32>| match value.parse::<u32>() {
            Ok(n) if range.contains(&n) => Ok(n),
            _ => Err(bad()),
        };
        let style = || match value {
            "trailing" => Ok(BreakStyle::Trailing),
            "leading" => Ok(BreakStyle::Leading),
            _ => Err(bad()),
        };
        let flag = || value.parse::<bool>().map_err(|_| bad());
        match name {
            "line-width" => self.line_width = number(20..1001)?,
            "indent-width" => self.indent_width = number(1..17)?,
            "use-tabs" => self.use_tabs = flag()?,
            "keyword-case" => self.keyword_case = case()?,
            "type-case" => self.type_case = case()?,
            "function-case" => self.function_case = case()?,
            "comma-style" => {
                self.comma_style = match value {
                    "trailing" => CommaStyle::Trailing,
                    "leading" => CommaStyle::Leading,
                    _ => return Err(bad()),
                }
            }
            "break-select" => self.break_select = flag()?,
            "break-from" => self.break_from = flag()?,
            "break-where" => self.break_where = flag()?,
            "break-case" => self.break_case = flag()?,
            "break-lists" => self.break_lists = flag()?,
            "break-with" => self.break_with = flag()?,
            "break-subqueries" => self.break_subqueries = flag()?,
            "break-values" => self.break_values = flag()?,
            "break-group-by" => self.break_group_by = flag()?,
            "break-conditions" => self.break_conditions = flag()?,
            "break-when" => self.break_when = flag()?,
            "break-all-then" => self.break_all_then = flag()?,
            "break-closing-then" => self.break_closing_then = flag()?,
            "break-then" => self.break_then = flag()?,
            "then-style" => {
                self.then_style = match value {
                    "indented" => ThenStyle::Indented,
                    "aligned" => ThenStyle::Aligned,
                    "trailing" => ThenStyle::Trailing,
                    _ => return Err(bad()),
                }
            }
            "on-style" => self.on_style = style()?,
            "break-operators" => self.break_operators = flag()?,
            "break-return" => self.break_return = flag()?,
            "break-merge" => self.break_merge = flag()?,
            "break-parentheses" => self.break_parentheses = flag()?,
            "break-on" => self.break_on = flag()?,
            "break-arguments" => self.break_arguments = flag()?,
            "break-alias" => self.break_alias = flag()?,
            "break-set" => self.break_set = flag()?,
            "break-columns" => self.break_columns = flag()?,
            "break-properties" => self.break_properties = flag()?,
            "break-table-functions" => self.break_table_functions = flag()?,
            "break-functions" => self.break_functions = flag()?,
            "indent-functions" => self.indent_functions = flag()?,
            "full-type-names" => self.full_type_names = flag()?,
            "standard-operators" => self.standard_operators = flag()?,
            "add-as" => self.add_as = flag()?,
            "add-semicolon" => self.add_semicolon = flag()?,
            "add-error-comments" => self.add_error_comments = flag()?,
            _ => return Err(format!("unknown option '{name}'")),
        }
        Ok(())
    }
}

/// A statement that was left unformatted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Byte offsets of the unexpected token.
    pub start: usize,
    pub end: usize,
    /// Byte offset of the same token in the formatted text.
    pub formatted_start: usize,
    /// 1-based position; the column counts characters.
    pub line: usize,
    pub column: usize,
    pub message: String,
}

#[derive(Debug)]
pub struct Formatted {
    pub text: String,
    pub problems: Vec<Problem>,
}

/// Formats all statements in `text`.
pub fn format(text: &str, opts: &Options) -> Formatted {
    format_range(text, None, opts)
}

/// Formats the statements that overlap `range` (byte offsets); all others are kept.
pub fn format_range(text: &str, range: Option<Range<usize>>, opts: &Options) -> Formatted {
    let (out, problems) = format_bytes(text.as_bytes(), range, opts);
    // Whole tokens are copied and only ASCII letters change, so this is still UTF-8.
    match String::from_utf8(out) {
        Ok(text) => Formatted { text, problems },
        Err(_) => Formatted { text: text.to_owned(), problems },
    }
}

/// Like `format_range` for text in any encoding that is a superset of ASCII.
pub fn format_bytes(text: &[u8], range: Option<Range<usize>>, opts: &Options) -> (Vec<u8>, Vec<Problem>) {
    let lexed = lexer::lex(text);
    if lexed.comments.iter().any(|c| is_error(text, c)) {
        return format_again(text, &lexed, range, opts);
    }
    let f = Formatter::new(text, &lexed, range, opts).run();
    (f.out, f.problems)
}

/// What the comments start with that `Options::add_error_comments` is about. It differs from
/// `-- renkov:`, because those are instructions from the user.
const ERROR: &[u8] = b"-- [renkov error] ";

/// Is it a comment of this formatter about an error, on a line of its own?
fn is_error(text: &[u8], c: &Comment) -> bool {
    c.own && text[c.start as usize..c.end as usize].starts_with(ERROR)
}

/// Formats text with comments about errors, which are removed first: what they say is out of
/// date, and edits may have moved them to other statements.
#[inline(never)]
fn format_again(text: &[u8], lexed: &Lexed, range: Option<Range<usize>>, opts: &Options) -> (Vec<u8>, Vec<Problem>) {
    let mut f = Formatter::new(text, lexed, range.clone(), opts);
    let newline = f.newline;
    let regions = f.regions();
    let mut span = 0..text.len();
    if range.is_some() {
        f = f.run();
        match f.touched {
            Some(touched) => span = touched,
            None => return (f.out, f.problems),
        }
    }
    // The lines to remove, and the text without them.
    let mut lines: Vec<Range<usize>> = Vec::new();
    let mut rest = Vec::with_capacity(text.len());
    let mut from = 0;
    for c in lexed.comments.iter().filter(|c| is_error(text, c)) {
        let at = c.start as usize;
        if !span.contains(&at) || regions.iter().any(|r| r.start <= at && at < r.end) {
            continue;
        }
        let start = at - text[from..at].iter().rev().take_while(|b| matches!(**b, b' ' | b'\t')).count();
        let end = text[at..].iter().position(|b| *b == b'\n').map_or(text.len(), |i| at + i + 1);
        rest.extend_from_slice(&text[from..start]);
        lines.push(start..end);
        from = end;
    }
    rest.extend_from_slice(&text[from..]);

    // How much of that is in front of `at`.
    let removed = |at: usize| lines.iter().take_while(|l| l.start < at).map(|l| l.end.min(at) - l.start).sum::<usize>();
    let range = range.map(|_| span.start - removed(span.start)..span.end - removed(span.end));
    let lexed = lexer::lex(&rest);
    let mut f = Formatter::new(&rest, &lexed, range, opts);
    f.newline = newline;
    let mut f = f.run();
    // Back to positions in `text`. Whole lines are gone, so the columns are the same.
    for p in &mut f.problems {
        let (mut bytes, mut count) = (0, 0);
        for l in &lines {
            if l.start - bytes > p.start {
                break;
            }
            bytes += l.len();
            count += 1;
        }
        p.start += bytes;
        p.end += bytes;
        p.line += count;
    }
    (f.out, f.problems)
}

/// What a comment like `-- renkov: ignore` asks for. Text behind it is allowed.
#[derive(Clone, Copy, PartialEq)]
enum Directive {
    Ignore,
    Start,
    End,
    List(ListStyle),
}

/// The layout of a list with a comment like `-- renkov: wrap 3` above its first item.
#[derive(Clone, Copy, PartialEq)]
enum ListStyle {
    /// As many items per line as fit.
    Fill,
    /// This many items per line, in columns.
    Columns(usize),
    /// As in the source.
    Keep,
}

impl Directive {
    /// Is it about text that is not formatted?
    fn is_ignore(self) -> bool {
        matches!(self, Directive::Ignore | Directive::Start | Directive::End)
    }

    fn parse(comment: &[u8]) -> Option<Directive> {
        let text = comment.trim_ascii();
        let text = match text.strip_prefix(b"--") {
            Some(rest) => rest,
            None => text.strip_prefix(b"/*")?.strip_suffix(b"*/")?,
        };
        let rest = text.trim_ascii().strip_prefix(b"renkov:")?.trim_ascii_start();
        let mut words = rest.split(|b| b.is_ascii_whitespace()).filter(|w| !w.is_empty());
        match words.next()? {
            b"ignore" => Some(Directive::Ignore),
            b"ignore-start" => Some(Directive::Start),
            b"ignore-end" => Some(Directive::End),
            b"wrap" => Some(Directive::List(match words.next()? {
                b"fill" => ListStyle::Fill,
                b"keep" => ListStyle::Keep,
                n => match std::str::from_utf8(n).ok()?.parse() {
                    Ok(n @ 1..=1000) => ListStyle::Columns(n),
                    _ => return None,
                },
            })),
            _ => None,
        }
    }
}

/// Text that is not touched: from an `ignore-start` comment through `ignore-end`.
struct Region {
    /// Index of the first comment.
    comment: u32,
    /// Index of the last comment, if there is one.
    last: Option<u32>,
    start: usize,
    end: usize,
}

struct Formatter<'a> {
    text: &'a [u8],
    lexed: &'a Lexed,
    range: Option<Range<usize>>,
    opts: &'a Options,
    newline: &'static [u8],
    out: Vec<u8>,
    problems: Vec<Problem>,
    /// Format statements with comments twice.
    settle: bool,
    /// The part of the text with the statements that overlap `range`.
    touched: Option<Range<usize>>,
    /// Line breaks in `out` up to an offset.
    lines: (usize, usize),
}

impl<'a> Formatter<'a> {
    fn new(text: &'a [u8], lexed: &'a Lexed, range: Option<Range<usize>>, opts: &'a Options) -> Self {
        let newline: &'static [u8] = match text.iter().position(|b| *b == b'\n') {
            Some(i) if i > 0 && text[i - 1] == b'\r' => b"\r\n",
            _ => b"\n",
        };
        let out = Vec::with_capacity(text.len() + text.len() / 4 + 16);
        Formatter { text, lexed, range, opts, newline, out, problems: Vec::new(), settle: true, touched: None, lines: (0, 0) }
    }

    fn is_op(&self, t: &Token, op: &[u8]) -> bool {
        t.kind == Kind::Op && &self.text[t.start as usize..t.end as usize] == op
    }

    fn directive(&self, c: &Comment) -> Option<Directive> {
        Directive::parse(&self.text[c.start as usize..c.end as usize])
    }

    /// All regions in order. One without an end reaches to the end of the text.
    #[inline(never)]
    fn regions(&self) -> Vec<Region> {
        let mut regions: Vec<Region> = Vec::new();
        let mut open = false;
        for (i, c) in self.lexed.comments.iter().enumerate() {
            match self.directive(c) {
                Some(Directive::Start) if !open => {
                    open = true;
                    regions.push(Region { comment: i as u32, last: None, start: c.start as usize, end: self.text.len() });
                }
                Some(Directive::End) if open => {
                    open = false;
                    let region = regions.last_mut().unwrap();
                    region.last = Some(i as u32);
                    region.end = c.end as usize;
                }
                _ => {}
            }
        }
        regions
    }

    /// Writes the comments up to the start of `region`, then all of the region.
    #[inline(never)]
    fn write_region(&mut self, region: &Region, lead_from: u32, source_end: usize, force_blank: bool) {
        if self.range.is_some() {
            self.out.extend_from_slice(&self.text[source_end..region.end]);
            return;
        }
        let eof = &self.lexed.tokens[self.lexed.tokens.len() - 1];
        self.lead_comments(eof, lead_from..region.comment + 1, true, force_blank);
        let c = &self.lexed.comments[region.comment as usize];
        if !c.own && !c.line {
            // The space that `lead_comments` writes; the text has its own.
            self.out.pop();
        }
        self.out.extend_from_slice(&self.text[c.end as usize..region.end]);
    }

    fn end_line(&mut self, blank: bool) {
        if self.out.is_empty() {
            return;
        }
        self.out.extend_from_slice(self.newline);
        if blank {
            self.out.extend_from_slice(self.newline);
        }
    }

    fn run(mut self) -> Self {
        let tokens = &self.lexed.tokens;
        let comments = &self.lexed.comments;
        let src = Source { text: self.text, tokens, comments };
        let mut printer = Printer::default();
        let mut parser = parser::Parser::new(self.text, tokens, comments, self.opts);
        let blocks = self.text.windows(2).any(|w| w == b"{%");
        let mut pos = 0;
        let mut previous_multiline = false;
        // Where the previous statement (and its comments) end in the source.
        let mut source_end = 0;
        // Comments before this index have been written.
        let mut taken = 0;
        // The previous statement is complete, so that `pos` is surely the start of another.
        let mut complete = true;

        let templates = blocks || self.text.windows(2).any(|w| w == b"{{");
        let add_semicolon = self.opts.add_semicolon && self.settle && !templates;
        let add_error_comments = self.opts.add_error_comments && self.settle && !templates;
        let regions = self.regions();
        let mut regions = regions.iter().peekable();

        loop {
            let first = &tokens[pos];
            if let Some(region) = regions.next_if(|r| r.comment < first.lead.1) {
                self.write_region(region, taken, source_end, previous_multiline);
                pos += tokens[pos..].iter().take_while(|t| t.kind != Kind::Eof && (t.start as usize) < region.end).count();
                taken = comments.partition_point(|c| (c.start as usize) < region.end) as u32;
                source_end = region.end;
                previous_multiline = true;
                complete = false;
                continue;
            }
            if first.kind == Kind::Eof {
                break;
            }
            // Statement text, without the comments in front of it.
            let start = self.out.len();
            parser.reset(pos);
            let parsed = self.parse_statement(&mut parser);
            let mut next = match &parsed {
                Ok(()) => parser.pos,
                Err(_) => self.recover(pos),
            };
            let last = &tokens[next - 1];
            // Comments behind the last token can belong to the statement as well.
            let lead_from = std::mem::replace(&mut taken, last.trail.1.max(last.lead.1));
            if parsed.is_ok() {
                taken = taken.max(parser.taken);
            }
            let mut end = if taken > last.lead.1 { comments[taken as usize - 1].end } else { last.end } as usize;
            let lead = lead_from..first.lead.1;
            let directive = |c: u32| self.directive(&comments[c as usize]);
            // A comment that is not above a part of the statement counts for all of it.
            let mut ignored = (lead.start..taken).any(|c| {
                (c < lead.end || !comments[c as usize].own) && directive(c) == Some(Directive::Ignore)
            });
            // Regions that start inside of the statement.
            let mut inside = Vec::new();
            while let Some(region) = regions.next_if(|r| r.start < end) {
                match region.last {
                    Some(last) if region.end <= end => {
                        ignored |= !comments[region.comment as usize].own || !comments[last as usize].own;
                        inside.push((region.comment, last));
                    }
                    _ => {
                        ignored = true;
                        end = end.max(region.end);
                        next += tokens[next..].iter().take_while(|t| t.kind != Kind::Eof && (t.start as usize) < end).count();
                        taken = comments.partition_point(|c| (c.start as usize) < end) as u32;
                    }
                }
            }
            let partly = !ignored && (lead.end..taken).any(|c| directive(c).is_some_and(Directive::is_ignore));
            if partly && parsed.is_ok() {
                ignored = !parser.write_ignored(lead.end, &inside);
            }

            let was_complete = std::mem::replace(&mut complete, parsed.is_ok() && next == parser.pos || self.is_command(pos));
            let lead_start = if lead.is_empty() { first.start } else { comments[lead.start as usize].start } as usize;

            if self.range.as_ref().is_some_and(|r| r.end <= lead_start || r.start >= end) {
                self.out.extend_from_slice(&self.text[source_end..end]);
                source_end = end;
                pos = next;
                previous_multiline = false;
                continue;
            }

            self.touched = Some(self.touched.take().map_or(lead_start, |t| t.start)..end);
            if add_semicolon && !ignored && parsed.is_ok() && self.is_alone(pos, next, was_complete) {
                parser.add_semicolon();
            }

            let mut body = Vec::new();
            let mut problem = None;
            match parsed {
                _ if ignored => {}
                Ok(()) => {
                    printer.print(&parser.cmds, &src, self.opts, self.newline, &mut body);
                    if !self.same_tokens(&body, pos, next, taken, &parser.cmds) {
                        body.clear();
                        ignored = partly;
                        problem = (!partly).then(|| (pos, "cannot be formatted safely".to_owned()));
                    } else if self.settle && taken > first.lead.1 {
                        // A comment in an unusual place may have moved to a better one,
                        // which can change the layout. Formatting again settles that.
                        for _ in 0..4 {
                            let again = lexer::lex(&body);
                            let mut f = Formatter::new(&body, &again, None, self.opts);
                            f.newline = self.newline;
                            f.settle = false;
                            let f = f.run();
                            if !f.problems.is_empty() || f.out == body {
                                break;
                            }
                            body = f.out;
                        }
                    }
                }
                Err(expected) => {
                    // A word of the next statement is not what is wrong with this one.
                    let end = if tokens[next].kind == Kind::Eof { next } else { next - 1 };
                    let found = parser.pos.min(end);
                    problem = Some((found, self.describe(found, expected)));
                }
            }
            if ignored || problem.is_some() {
                body.extend_from_slice(&self.text[first.start as usize..end]);
            }

            let multiline = body.contains(&b'\n');
            let keep = self.range.is_some();
            if keep {
                // Leave the space between statements alone.
                self.out.extend_from_slice(&self.text[source_end..lead_start]);
            }
            let blank = previous_multiline || multiline;
            let line = self.lead_comments(first, lead, !keep, start > 0 && blank);
            if let Some((at, message)) = problem {
                if add_error_comments && !message.is_empty() {
                    // White space at the end of the text may be removed.
                    let before = if at < next {
                        &self.text[first.start as usize..tokens[at].start as usize]
                    } else {
                        self.text[first.start as usize..end].trim_ascii_end()
                    };
                    self.write_error(line, &message, before);
                }
                self.report(at, message, self.out.len() + (tokens[at].start - first.start) as usize);
            }
            self.out.extend_from_slice(&body);
            previous_multiline = multiline;
            source_end = end;
            pos = next;
        }

        let eof = &tokens[pos];
        if self.range.is_some() {
            self.out.extend_from_slice(&self.text[source_end..]);
        } else {
            self.lead_comments(eof, taken..eof.lead.1, true, false);
            // Keep a final line break, but do not add one: the text may be a selection.
            while self.out.last().is_some_and(|b| matches!(*b, b'\n' | b'\r' | b' ')) {
                self.out.pop();
            }
            if self.text.last() == Some(&b'\n') && !self.out.is_empty() {
                self.out.extend_from_slice(self.newline);
            }
        }
        self
    }

    /// Whether the tokens are surely a whole statement: what looks like the next one could
    /// be a clause unknown to the parser, and an ignored region could end within a statement.
    #[inline(never)]
    fn is_alone(&self, pos: usize, next: usize, complete: bool) -> bool {
        let tokens = &self.lexed.tokens;
        if pos > 0 && !complete && !self.is_op(&tokens[pos - 1], b";") {
            return false;
        }
        if tokens[next].kind == Kind::Eof || self.is_op(&tokens[next - 1], b";") || self.is_command(next) {
            return true;
        }
        let mut parser = parser::Parser::new(self.text, tokens, &self.lexed.comments, self.opts);
        parser.reset(next);
        self.parse_statement(&mut parser).is_ok()
    }

    fn parse_statement(&self, p: &mut parser::Parser) -> parser::R {
        let first = &self.lexed.tokens[p.pos];
        if self.is_op(first, b";") {
            p.finish();
            return Ok(());
        }
        if self.is_command(p.pos) {
            return Err("");
        }
        p.statement()?;
        if self.is_op(&self.lexed.tokens[p.pos], b";") {
            p.finish();
        } else if !p.at_statement_end() {
            return Err("end of statement");
        } else {
            p.closing_tags();
        }
        p.comments_below();
        Ok(())
    }

    /// Client commands like `@set x = 1` and dbt's `{{ config(..) }}` are a line of
    /// their own and are not touched.
    fn is_command(&self, pos: usize) -> bool {
        let tokens = &self.lexed.tokens;
        let t = &tokens[pos];
        self.is_op(t, b"@")
            || t.kind == Kind::Word
                && matches!(self.text[t.start as usize], b'{' | b'$')
                && (tokens[pos + 1].newlines > 0 || tokens[pos + 1].kind == Kind::Eof)
    }

    /// Index behind the statement at `pos`, which could not be parsed.
    fn recover(&self, pos: usize) -> usize {
        let tokens = &self.lexed.tokens;
        let line_only = self.is_command(pos);
        let mut i = pos;
        let mut routine = false;
        let mut depth = 0i32;
        loop {
            let t = &tokens[i];
            if t.kind == Kind::Eof || line_only && i > pos && t.newlines > 0 {
                return i;
            }
            // Semicolons inside of routines do not end the statement.
            match t.kw {
                FUNCTION if i - pos < 4 => routine = true,
                BEGIN if routine => depth += 1,
                CASE if routine && tokens[i.max(1) - 1].kw != END => depth += 1,
                END if routine && !matches!(tokens[i + 1].kw, IF | LOOP | WHILE | REPEAT) => depth -= 1,
                _ => {}
            }
            i += 1;
            if self.is_op(t, b";") && depth <= 0 {
                return i;
            }
        }
    }

    /// Writes a comment with `message` above the line that starts at `line`. `before` is the
    /// text from the start of the statement to the unexpected token.
    #[inline(never)]
    fn write_error(&mut self, line: usize, message: &str, before: &[u8]) {
        let breaks = |text: &[u8]| text.iter().filter(|b| **b == b'\n').count();
        let blanks = self.out[..line].iter().rev().take_while(|b| matches!(**b, b' ' | b'\t')).count();
        let line = line - blanks;
        let mut rest = self.out.split_off(line);
        if self.out.last().is_some_and(|b| *b != b'\n') {
            // Only part of the text is formatted, and another statement is on the same line.
            self.out.extend_from_slice(self.newline);
        }
        self.lines = (self.out.len(), self.lines.1 + breaks(&self.out[self.lines.0..]));

        let length = rest.len();
        rest.extend_from_slice(before);
        let row = self.lines.1 + 2 + breaks(&rest);
        let last = rest.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        let column = rest[last..].iter().filter(|b| **b & 0xc0 != 0x80).count() + 1;
        rest.truncate(length);

        // One line, without `${..}`, which DBeaver replaces in comments as well, and without
        // characters that text in another encoding does not have.
        let message: String = message
            .chars()
            .filter(|c| !matches!(c, '{' | '}'))
            .map(|c| match c {
                '\u{fffd}' => '?',
                c if c.is_whitespace() || c.is_control() => ' ',
                c => c,
            })
            .collect();
        self.out.extend_from_slice(ERROR);
        self.out.extend_from_slice(format!("{row}:{column} {}", message.trim_end()).as_bytes());
        self.out.extend_from_slice(self.newline);
        self.out.append(&mut rest);
    }

    /// Comments in front of a statement (or the end), separated from what is before. Returns
    /// where the line starts on which the statement does, or the comments in front of it.
    fn lead_comments(&mut self, t: &Token, lead: Range<u32>, separate: bool, force_blank: bool) -> usize {
        let comments = &self.lexed.comments[lead.start as usize..lead.end as usize];
        let mut own = true;
        let mut line = self.out.len();
        for (i, c) in comments.iter().enumerate() {
            if own && (separate || i > 0) {
                self.end_line(c.blank_before || i == 0 && force_blank);
            }
            if own {
                line = self.out.len();
            }
            self.out.extend_from_slice(&self.text[c.start as usize..c.end as usize]);
            own = c.own || c.line;
            if !own {
                self.out.push(b' ');
            }
        }
        if t.kind == Kind::Eof {
            return line;
        }
        if comments.is_empty() {
            if separate {
                self.end_line(force_blank || t.newlines > 1);
            }
            line = self.out.len();
        } else if own {
            let last = comments[comments.len() - 1].end as usize;
            let gap = self.text[last..t.start as usize].iter().filter(|b| **b == b'\n').count();
            self.end_line(gap > 1);
            line = self.out.len();
        }
        line
    }

    /// Checks that `body` consists of the tokens `from..to` and their comments, except for
    /// what `cmds` add (`AS` and a semicolon) or write in another way (types).
    #[inline(never)]
    fn same_tokens(&self, body: &[u8], from: usize, to: usize, comments_to: u32, cmds: &[Cmd]) -> bool {
        let (mut added, mut removed) = (0, 0);
        let mut semicolon = false;
        let mut subs: Vec<(usize, Sub)> = Vec::new();
        for c in cmds {
            match *c {
                Cmd::As => added += 1,
                Cmd::Sub(k, _, sub) | Cmd::Last(k, _, sub) => {
                    semicolon |= matches!(c, Cmd::Last(..));
                    removed += (sub == Sub::Empty) as usize;
                    if sub != Sub::No {
                        subs.push((k as usize - from, sub));
                    }
                }
                _ => {}
            }
        }
        let mut subs = subs.into_iter().peekable();
        let old = &self.lexed.tokens[from..to];
        let new = lexer::lex(body);
        if new.tokens.len() + removed != old.len() + added + semicolon as usize + 1 {
            return false;
        }
        let mut new_tokens = new.tokens.iter();
        // Template tags have to stay between the same tokens. Count those in front of each.
        let tags = |all: &[Comment], text: &[u8]| -> Vec<u32> {
            all.iter().enumerate().filter(|(_, c)| c.is_tag(text)).map(|(i, _)| i as u32).collect()
        };
        let mut old_tags = tags(&self.lexed.comments, self.text);
        old_tags.retain(|c| *c >= old[0].lead.1);
        let new_tags = tags(&new.comments, body);
        let same = old.iter().enumerate().all(|(i, a)| {
            let sub = subs.next_if(|s| s.0 == i).map_or(Sub::No, |s| s.1);
            if sub == Sub::Empty {
                return a.kw == PRECISION;
            }
            let Some(mut b) = new_tokens.next() else { return false };
            if b.kw == AS && a.kw != AS {
                match new_tokens.next() {
                    Some(next) => b = next,
                    None => return false,
                }
            }
            let x = sub.text(&self.text[a.start as usize..a.end as usize]);
            let y = &body[b.start as usize..b.end as usize];
            let before = |tags: &[u32], t: &Token| tags.partition_point(|c| *c < t.lead.1);
            if !new_tags.is_empty() && i > 0 && before(&old_tags, a) != before(&new_tags, b) {
                return false;
            }
            a.kind == b.kind
                && if a.kind == Kind::Word && !x.contains(&b'{') { x.eq_ignore_ascii_case(y) } else { x == y }
        });
        let semicolon_missing =
            semicolon && !new_tokens.next().is_some_and(|t| &body[t.start as usize..t.end as usize] == b";");
        if !same || subs.next().is_some() || semicolon_missing {
            return false;
        }
        let all = &self.lexed.comments;
        // Comments in front of the first token are written by `lead_comments`.
        let a = old[0].lead.1 as usize;
        let b = (comments_to as usize).max(a);
        let old = &all[a..b];
        if old.len() != new.comments.len() {
            return false;
        }
        if old.is_empty() {
            return true;
        }
        let mut x: Vec<_> = old.iter().map(|c| &self.text[c.start as usize..c.end as usize]).collect();
        let mut y: Vec<_> = new.comments.iter().map(|c| &body[c.start as usize..c.end as usize]).collect();
        x.sort_unstable();
        y.sort_unstable();
        x == y
    }

    fn describe(&self, at: usize, expected: &str) -> String {
        if expected.is_empty() {
            return String::new();
        }
        if expected == parser::TOO_DEEP {
            return expected.to_owned();
        }
        let t = &self.lexed.tokens[at];
        match t.kind {
            Kind::Eof => format!("unexpected end, expected {expected}"),
            Kind::Bad => "unterminated string, name or comment".to_owned(),
            _ => {
                let text = &self.text[t.start as usize..t.end as usize];
                let text = String::from_utf8_lossy(text);
                let short: String = text.chars().take(40).collect();
                format!("unexpected '{short}', expected {expected}")
            }
        }
    }

    fn report(&mut self, at: usize, message: String, formatted_start: usize) {
        if message.is_empty() {
            return;
        }
        let t = &self.lexed.tokens[at];
        let before = &self.text[..t.start as usize];
        let line_start = before.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        self.problems.push(Problem {
            start: t.start as usize,
            end: (t.end as usize).min(t.start as usize + 200),
            formatted_start,
            line: before.iter().filter(|b| **b == b'\n').count() + 1,
            column: before[line_start..].iter().filter(|b| **b & 0xc0 != 0x80).count() + 1,
            message,
        });
    }
}
