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
    assert_eq!(r.text, "SELECT\n    1;\n\nselect  a  from ;\n\nSELECT\n    2");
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
    assert_eq!(r.text, format!("{sql}\n\nSELECT\n    1"));
}

#[test]
fn names_that_are_keywords_keep_their_case() {
    assert_eq!(
        fmt("select date, Year, t.comment, first, value from Data.schema where type = 1 order by last"),
        "SELECT\n    date,\n    Year,\n    t.comment,\n    first,\n    value\nFROM\n    Data.schema\nWHERE\n    type = 1\nORDER BY last"
    );
}

#[test]
fn minus_signs_do_not_become_a_comment() {
    assert_eq!(fmt("select - -1, a - - b"), "SELECT\n    - -1,\n    a - -b");
}

#[test]
fn line_breaks_and_encodings() {
    assert_eq!(fmt("select 1;\r\nselect a,b\r\n"), "SELECT\r\n    1;\r\n\r\nSELECT\r\n    a,\r\n    b\r\n");
    // CP949, as saved by some editors on Windows.
    let (out, problems) = format_bytes(b"select '\xc7\xd1\xb1\xdb'", None, &Options::default());
    assert_eq!((out.as_slice(), problems.len()), (&b"SELECT\n    '\xc7\xd1\xb1\xdb'"[..], 0));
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
        "select\n\ta\n\t, count(*)\n\t, cast(b as bigint)\nfrom\n\tt"
    );
    assert!(Options::default().set("line-width", "5").is_err());
    assert!(Options::default().set("nope", "5").is_err());
}

#[test]
fn short_clauses_and_missing_as() {
    let sql = "select case when a then 1 end x from t u where a having b";
    assert_eq!(
        fmt(sql),
        "SELECT\n    CASE\n        WHEN a THEN 1\n    END AS x\nFROM\n    t AS u\nWHERE\n    a\nHAVING\n    b"
    );
    let all = ["break-select", "break-from", "break-where", "break-case", "add-as"];
    let off = |on: &str| with(sql, &all.map(|o| (o, if o == on { "true" } else { "false" })));
    assert_eq!(off(""), "SELECT CASE WHEN a THEN 1 END x\nFROM t u\nWHERE a\nHAVING b");
    assert_eq!(off("break-select"), "SELECT\n    CASE WHEN a THEN 1 END x\nFROM t u\nWHERE a\nHAVING b");
    assert_eq!(off("break-from"), "SELECT CASE WHEN a THEN 1 END x\nFROM\n    t u\nWHERE a\nHAVING b");
    assert_eq!(off("break-where"), "SELECT CASE WHEN a THEN 1 END x\nFROM t u\nWHERE\n    a\nHAVING\n    b");
    assert_eq!(off("add-as"), "SELECT CASE WHEN a THEN 1 END AS x\nFROM t AS u\nWHERE a\nHAVING b");
    assert!(off("break-case").contains("    WHEN a THEN 1\n"));
}

#[test]
fn long_lists() {
    let sql = "select array[1, 2, 3] from t where a in ('x', 'y') group by a, b order by a, b";
    assert_eq!(
        fmt(sql),
        "SELECT\n    ARRAY[1, 2, 3]\nFROM\n    t\nWHERE\n    a IN ('x', 'y')\nGROUP BY a, b\nORDER BY a, b"
    );
    let sql = format!("select 1 from t where a in ({}1)", "1000, ".repeat(5));
    let narrow = |options: &[(&str, &str)]| with(&sql, &[&[("line-width", "30")], options].concat());
    let item = "        1000,\n".repeat(5);
    assert!(narrow(&[]).ends_with(&format!("a IN (\n{item}        1\n    )")));
    assert!(narrow(&[("comma-style", "leading")]).contains("        1000\n        , 1000\n"));
    assert!(narrow(&[("break-lists", "false")]).contains("        1000, 1000, 1000,\n"));
    let clause = |kw: &str| with(&format!("select 1 from t {kw} aaaaaaaaaa, bbbbbbbbbb, c"), &[("line-width", "30")]);
    assert!(clause("group by").ends_with("GROUP BY\n    aaaaaaaaaa,\n    bbbbbbbbbb,\n    c"));
    assert!(clause("order by").ends_with("ORDER BY\n    aaaaaaaaaa,\n    bbbbbbbbbb,\n    c"));
}

#[test]
fn ignore_comments() {
    let one = "SELECT\n    1;\n";
    // The next statement only.
    assert_eq!(
        fmt("select 1;\n-- renkov: ignore\nselect  a,b\n  from t; -- x\nselect 1;\n"),
        format!("{one}\n-- renkov: ignore\nselect  a,b\n  from t; -- x\n\n{one}")
    );
    // Inside of the statement, as a block comment and with a reason.
    assert_eq!(fmt("select  a, /*renkov:ignore by hand */ b"), "select  a, /*renkov:ignore by hand */ b");
    assert_eq!(fmt("-- renkov: ignored\nselect  a"), "-- renkov: ignored\nSELECT\n    a");
    // Not reported either.
    assert_eq!(fmt("-- renkov: ignore\nselect  from"), "-- renkov: ignore\nselect  from");

    // Everything in between, even if it is not SQL.
    let off = "-- renkov: ignore-start\nselect  1;\n\n\n   -- c\n  not (sql\n-- renkov: ignore-end";
    assert_eq!(fmt(&format!("select 1;\n{off}\nselect 1;\n")), format!("{one}\n{off}\n\n{one}"));
    assert_eq!(fmt(&format!("{off}\n{off}\n")), format!("{off}\n\n{off}\n"));
    // Comments behind the end are not lost.
    let sql = "-- renkov: ignore-start\nselect /* renkov: ignore-end */ -- c\n  a;";
    assert!(format(sql, &Options::default()).text.contains("-- c\n"));
    // Without an end, up to the end of the text.
    let open = "-- renkov: ignore-start\nselect  1;\nselect  2;\n";
    assert_eq!(fmt(open), open);
    // A region that starts or ends inside of a statement keeps the whole statement.
    let part = "select  a,\n-- renkov: ignore-start\n  b,\n-- renkov: ignore-end\n  c;";
    assert_eq!(fmt(&format!("{part}\nselect 1;\n")), format!("{part}\n\n{one}"));

    let sql = format!("{off}\nselect  2;\nselect  3;");
    let at = sql.find('2').unwrap();
    let r = format_range(&sql, Some(at..at + 1), &Options::default());
    assert_eq!(r.text, format!("{off}\nSELECT\n    2;\nselect  3;"));
}

#[test]
fn list_comments() {
    let list = |style: &str, sql: &str| {
        let text = fmt(&format!("select 1 from t where x in (\n-- renkov: list {style}\n{sql}) and y in (1,2)"));
        text[text.find("list ").unwrap()..].to_owned()
    };
    let items = "'a','bb','ccc',\n 'dd','e'";
    assert_eq!(
        list("2", items),
        "list 2\n        'a',   'bb',\n        'ccc', 'dd',\n        'e'\n    )\n    AND y IN (1, 2)"
    );
    assert_eq!(list("fill", items), "list fill\n        'a', 'bb', 'ccc', 'dd', 'e'\n    )\n    AND y IN (1, 2)");
    assert_eq!(list("1", "1, 2"), "list 1\n        1,\n        2\n    )\n    AND y IN (1, 2)");
    assert_eq!(
        list("keep", "'a','bb',\n     'ccc'-- c\n"),
        "list keep\n'a','bb',\n     'ccc' -- c\n    )\n    AND y IN (1, 2)"
    );
    let numbers = format!("{}1", "1000, ".repeat(40));
    assert!(list("fill", &numbers).starts_with(&format!("list fill\n        {}\n", ["1000,"; 15].join(" "))));

    let clause = |style: &str| {
        let text = fmt(&format!("select 1 from t group by /* c */ -- d\n -- renkov: list {style}\n a,b,\n  c limit 1"));
        text[text.find("list ").unwrap()..].to_owned()
    };
    assert_eq!(clause("2"), "list 2\n    a, b,\n    c\nLIMIT 1");
    assert_eq!(clause("fill"), "list fill\n    a, b, c\nLIMIT 1");
    assert_eq!(clause("keep"), "list keep\n a,b,\n  c\nLIMIT 1");
    // An item with a comment ends the line.
    assert_eq!(clause("3\n x, y -- z\n,"), "list 3\n    x, y, -- z\n    a, b, c\nLIMIT 1");
    // Without the option all lists are filled.
    let long = format!("select 1 from t group by {}1 order by {}1", "a, ".repeat(60), "b, ".repeat(60));
    let filled = with(&long, &[("break-lists", "false")]);
    assert!(filled.contains("GROUP BY\n    a, a, a,") && filled.contains("ORDER BY\n    b, b, b,"));
    assert_eq!(filled, with(&filled, &[("break-lists", "false")]));
    // Inner lists have their own layout, except in lists that are kept.
    assert!(list("1", "f(array[1,2]),2").starts_with("list 1\n        f(ARRAY[1, 2]),\n        2\n"));
    assert!(list("keep", "f(array[1,2]),2").starts_with("list keep\nf(array[1,2]),2\n"));
    // `ignore` comes first.
    let sql = "-- renkov: ignore\nselect 1 group by\n-- renkov: list 2\n1,2,3";
    assert_eq!(fmt(sql), sql);
    // Only a comment on its own line counts.
    assert!(fmt("select a in ( -- renkov: list 2\n 1, 2)").contains("        1,\n        2\n"));
}

/// Directives in random places neither break anything nor touch ignored text.
#[test]
#[ignore]
fn fuzz_directives() {
    let text = std::fs::read_to_string(std::env::var("CORPUS").unwrap()).unwrap();
    let scripts: Vec<&str> = text.split('\0').collect();
    let mut seed = 1u64;
    let mut random = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    for round in 0..20000 {
        let mut sql = String::new();
        for _ in 0..3 {
            sql += scripts[random(scripts.len())];
            sql += [";\n", "\n;", ";", ";\n\n"][random(4)];
        }
        for _ in 0..random(4) {
            let lines: Vec<usize> = sql.match_indices([' ', '\n']).map(|(i, _)| i).collect();
            let style = ["1", "2", "3", "fill", "keep"][random(5)];
            sql.insert_str(lines[random(lines.len())], &format!("\n-- renkov: list {style}\n"));
        }
        for _ in 0..random(3) {
            let spaces: Vec<usize> = sql.match_indices([' ', '\n']).map(|(i, _)| i).collect();
            let word = ["ignore", "ignore-start", "ignore-end", "ignore-end"][random(4)];
            let c = [format!("\n-- renkov: {word}\n"), format!(" /* renkov: {word} */ "), format!(" -- renkov: {word}\n")];
            sql.insert_str(spaces[random(spaces.len())], &c[random(3)]);
        }
        let once = format(&sql, &Options::default());
        let twice = format(&once.text, &Options::default());
        // White space next to comments in odd places can still change.
        let dense = |s: &str| s.split_whitespace().collect::<String>();
        assert_eq!(dense(&once.text), dense(&twice.text), "round {round}\n{sql}");
        let lexed = lexer::lex(sql.as_bytes());
        let comments = |s: &str, l: &Lexed| {
            let mut c: Vec<_> = l.comments.iter().map(|c| s[c.start as usize..c.end as usize].to_owned()).collect();
            c.sort();
            c
        };
        let new = lexer::lex(once.text.as_bytes());
        assert_eq!(comments(&sql, &lexed), comments(&once.text, &new), "round {round}\n{sql}");
        let words = |s: &str, l: &Lexed| {
            let text = l.tokens.iter().map(|t| s[t.start as usize..t.end as usize].trim_end().to_ascii_lowercase());
            text.filter(|t| t != "as").collect::<Vec<_>>()
        };
        assert_eq!(words(&sql, &lexed), words(&once.text, &new), "round {round}\n{sql}");
        for r in Formatter::new(sql.as_bytes(), &lexed, None, &Options::default()).regions() {
            assert!(once.text.contains(sql[r.start..r.end].trim_end()), "round {round}\n{sql}\n---\n{}", once.text);
        }
        let at = random(sql.len());
        format_range(&sql, Some(at..at + 1), &Options::default());
    }
}

#[test]
fn added_as() {
    // Comments stay with the alias, and quoted names work as well.
    assert!(fmt("select a /* c */ b, 1 \"x y\"").ends_with("a /* c */ AS b,\n    1 AS \"x y\""));
    assert!(fmt("merge into t a using s on a.x = s.x when matched then delete").starts_with("MERGE INTO t AS a\n"));
    // A template may stand for something else than an alias.
    assert!(fmt("select a from t {{ sample }}").ends_with("t {{ sample }}"));
    // The case follows the statement if it is preserved.
    assert!(with("select a b", &[("keyword-case", "preserve")]).ends_with("a as b"));
    assert!(with("SELECT a b", &[("keyword-case", "preserve")]).ends_with("a AS b"));
}

#[test]
fn range_touches_only_its_statements() {
    let sql = "-- a\nselect  1 ;\n\n\n-- b\nselect  2 ; -- c\nselect  3";
    let at = sql.find('2').unwrap();
    let r = format_range(sql, Some(at..at + 1), &Options::default());
    assert_eq!(r.text, "-- a\nselect  1 ;\n\n\n-- b\nSELECT\n    2; -- c\nselect  3");
}

#[test]
fn nesting_is_limited() {
    let nested = |n: usize| format!("select {}1{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(format(&nested(100), &Options::default()).problems.len(), 0);
    assert_eq!(format(&nested(100_000), &Options::default()).problems[0].message, "nested too deeply");
}
