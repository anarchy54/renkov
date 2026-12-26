use crate::*;

fn fmt(sql: &str) -> String {
    let r = format(sql, &Options::default());
    assert_eq!(r.problems, [], "{sql}");
    assert_eq!(format(&r.text, &Options::default()).text, r.text, "not stable");
    r.text
}

fn with(sql: &str, options: &[(&str, &str)]) -> String {
    let mut o = Options::default();
    for (k, v) in options {
        o.set(k, v).unwrap();
    }
    format(sql, &o).text
}

/// testdata/NAME.in.sql is formatted and compared with testdata/NAME.out.sql.
/// `UPDATE=1 cargo test` writes the expected files.
#[test]
fn golden_files() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");
    let mut n = 0;
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path().to_str().unwrap().to_owned();
        let Some(base) = path.strip_suffix(".in.sql") else { continue };
        let out = fmt(&std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n"));
        let expected = format!("{base}.out.sql");
        if std::env::var_os("UPDATE").is_some() {
            std::fs::write(&expected, &out).unwrap();
        }
        assert_eq!(out, std::fs::read_to_string(&expected).unwrap().replace("\r\n", "\n"), "{path}");
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn invalid_statements_are_kept() {
    let r = format("select  1;select  a  from ;\nselect  2", &Options::default());
    assert_eq!(r.text, "SELECT 1;\nselect  a  from ;\nSELECT 2");
    assert_eq!(r.problems.len(), 1);
    let p = &r.problems[0];
    assert_eq!((p.line, p.column), (1, 27));
    assert_eq!(&r.text[p.formatted_start..p.formatted_start + 1], ";");
    assert_eq!(format("select 'a", &Options::default()).text, "select 'a");
}

#[test]
fn invalid_routine_is_kept_as_a_whole() {
    let sql = "create function f() returns int begin return 1; oops; if a then return 2; end if; end;";
    let r = format(&format!("{sql}\nselect  1"), &Options::default());
    assert_eq!(r.text, format!("{sql}\nSELECT 1"));
}

#[test]
fn names_that_are_keywords_keep_their_case() {
    assert_eq!(
        fmt("select date, Year, t.comment, first, value from Data.schema where type = 1 order by last"),
        "SELECT\n    date,\n    Year,\n    t.comment,\n    first,\n    value\nFROM Data.schema\nWHERE type = 1\nORDER BY last"
    );
}

#[test]
fn minus_signs_do_not_become_a_comment() {
    assert_eq!(fmt("select - -1, a - - b"), "SELECT\n    - -1,\n    a - -b");
}

#[test]
fn line_breaks_and_encodings() {
    assert_eq!(fmt("select 1;\r\nselect a,b\r\n"), "SELECT 1;\r\n\r\nSELECT\r\n    a,\r\n    b\r\n");
    // CP949, as saved by some editors on Windows.
    let (out, problems) = format_bytes(b"select '\xc7\xd1\xb1\xdb'", None, &Options::default());
    assert_eq!((out.as_slice(), problems.len()), (&b"SELECT '\xc7\xd1\xb1\xdb'"[..], 0));
}

#[test]
fn korean_counts_as_two_columns() {
    let sql = "select f('가나다라마바사아자차카타파하', '가나다라마바사아자차카타파하')";
    assert!(!with(sql, &[("line-width", "80")]).contains("f(\n"));
    assert!(with(sql, &[("line-width", "65")]).contains("f(\n"));
}

#[test]
fn options() {
    let sql = "SELECT a, COUNT(*), cast(b AS bigint) FROM t";
    assert_eq!(
        with(sql, &[("keyword-case", "lower"), ("type-case", "preserve"), ("function-case", "lower"), ("comma-style", "leading"), ("use-tabs", "true")]),
        "select\n\ta\n\t, count(*)\n\t, cast(b as bigint)\nfrom t"
    );
    assert!(Options::default().set("line-width", "5").is_err());
    assert!(Options::default().set("nope", "5").is_err());
}

#[test]
fn range_touches_only_its_statements() {
    let sql = "-- a\nselect  1 ;\n\n\n-- b\nselect  2 ; -- c\nselect  3";
    let at = sql.find('2').unwrap();
    let r = format_range(sql, Some(at..at + 1), &Options::default());
    assert_eq!(r.text, "-- a\nselect  1 ;\n\n\n-- b\nSELECT 2; -- c\nselect  3");
}

#[test]
fn nesting_is_limited() {
    let nested = |n: usize| format!("select {}1{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(format(&nested(100), &Options::default()).problems.len(), 0);
    assert_eq!(format(&nested(100_000), &Options::default()).problems[0].message, "nested too deeply");
}
