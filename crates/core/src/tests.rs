use crate::*;

/// The defaults, but without adding semicolons, so that they do not clutter the tests.
fn plain() -> Options {
    Options { add_semicolon: false, ..Options::default() }
}

fn fmt(sql: &str) -> String {
    let r = format(sql, &plain());
    assert_eq!(r.problems, [], "{sql}");
    assert_eq!(format(&r.text, &plain()).text, r.text, "not stable");
    r.text
}

fn with(sql: &str, options: &[(&str, &str)]) -> String {
    let mut o = plain();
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
    let r = format("select  1;select  a  from ;\nselect  2", &plain());
    assert_eq!(r.text, "SELECT\n    1;\n\nselect  a  from ;\n\nSELECT\n    2");
    assert_eq!(r.problems.len(), 1);
    let p = &r.problems[0];
    assert_eq!((p.line, p.column), (1, 27));
    assert_eq!(&r.text[p.formatted_start..p.formatted_start + 1], ";");
    assert_eq!(format("select 'a", &plain()).text, "select 'a");
}

#[test]
fn invalid_routine_is_kept_as_a_whole() {
    let sql = "create function f() returns int begin return 1; oops; if a then return 2; end if; end;";
    let r = format(&format!("{sql}\nselect  1"), &plain());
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
    let (out, problems) = format_bytes(b"select '\xc7\xd1\xb1\xdb'", None, &plain());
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
    // All of the statement if there is nothing right below. Also as a block comment and
    // with a reason.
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
    assert!(format(sql, &plain()).text.contains("-- c\n"));
    // Without an end, up to the end of the text.
    let open = "-- renkov: ignore-start\nselect  1;\nselect  2;\n";
    assert_eq!(fmt(open), open);
    // A region that does not have its own lines, or no end, keeps the whole statement.
    let part = "select  a, -- renkov: ignore-start\n  b,\n-- renkov: ignore-end\n  c;";
    assert_eq!(fmt(&format!("{part}\nselect 1;\n")), format!("{part}\n\n{one}"));

    let sql = format!("{off}\nselect  2;\nselect  3;");
    let at = sql.find('2').unwrap();
    let r = format_range(&sql, Some(at..at + 1), &plain());
    assert_eq!(r.text, format!("{off}\nSELECT\n    2;\nselect  3;"));
}

#[test]
fn ignore_parts_of_statements() {
    let one = |sql: &str, expected: &str| assert_eq!(fmt(sql), expected);
    // Columns, with the comma in front as well.
    one(
        "select a,\n-- renkov: ignore\n  b  +1   as c, -- x\n  d+1",
        "SELECT\n    a,\n    -- renkov: ignore\n  b  +1   as c, -- x\n    d + 1",
    );
    one(
        "select a\n  -- renkov: ignore\n  , b  +1\n  , c+1",
        "SELECT\n    a\n    -- renkov: ignore\n  , b  +1,\n    c + 1",
    );
    // One condition of a chain, the first or a later one.
    one(
        "select 1 from t where\n-- renkov: ignore\n  a  =1 and b=2 or c=3",
        "SELECT\n    1\nFROM\n    t\nWHERE\n    -- renkov: ignore\n  a  =1 AND b = 2\n    OR c = 3",
    );
    one(
        "delete from t where a=1\n-- renkov: ignore\n and  b=2 and c=3",
        "DELETE FROM t\nWHERE\n    a = 1\n    -- renkov: ignore\n and  b=2\n    AND c = 3",
    );
    // Tables, joins, clauses, queries and branches of CASE.
    one(
        "select 1 from a\n-- renkov: ignore\n left  join b on x=y\n join c on x=z\n-- renkov: ignore\ngroup by 1,2\norder by 1,2",
        "SELECT\n    1\nFROM\n    a\n    -- renkov: ignore\n left  join b on x=y\n    JOIN c ON x = z\n-- renkov: ignore\n\
         group by 1,2\nORDER BY 1, 2",
    );
    one(
        "with\n-- renkov: ignore\na as (select  1), b as (\n-- renkov: ignore\n  select  2\n) select case\n-- renkov: ignore\n when a  then b else c+1 end",
        "WITH\n    -- renkov: ignore\na as (select  1),\n    b AS (\n        -- renkov: ignore\n  select  2\n    )\nSELECT\n    CASE\n        \
         -- renkov: ignore\n when a  then b\n        ELSE c + 1\n    END",
    );
    // A region does not have to match columns or conditions.
    one(
        "select a+1,\n-- renkov: ignore-start\n  b  +1,\n\n  c  +\n-- renkov: ignore-end\n d+1, e+1 from t",
        "SELECT\n    a + 1,\n    -- renkov: ignore-start\n  b  +1,\n\n  c  +\n    -- renkov: ignore-end\n    d + 1,\n    e + 1\nFROM\n    t",
    );
    one(
        "select 1 from t where\n-- renkov: ignore-start\n  a>1   and b>2\n  and c  <5  -- c\n-- renkov: ignore-end\n and d=1",
        "SELECT\n    1\nFROM\n    t\nWHERE\n    -- renkov: ignore-start\n  a>1   and b>2\n  and c  <5  -- c\n    -- renkov: ignore-end\n    AND d = 1",
    );
    // Where nothing starts that could be ignored on its own, all of the statement is.
    let sql = "select  a +\n-- renkov: ignore\n  b from t";
    one(sql, sql);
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
    assert!(list("fill", &numbers).starts_with(&format!("list fill\n        {}\n", ["1000,"; 12].join(" "))));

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

#[test]
fn missing_semicolons() {
    let one = |sql: &str| format(sql, &Options::default()).text;
    let done = "SELECT\n    1;\n";
    assert_eq!(one("select 1\n"), done);
    assert_eq!(one("select 1;\n"), done);
    assert_eq!(one("select 1 ;"), "SELECT\n    1;");
    // In front of comments, and only once.
    assert_eq!(one("select 1 -- c\n"), "SELECT\n    1; -- c\n");
    assert_eq!(one(&one("select 1 /* c */\n-- d\n")), one("select 1 /* c */\n-- d\n"));
    assert_eq!(one("select 1\nshow tables"), "SELECT\n    1;\n\nSHOW TABLES;");
    // Not if it is unsure where the statement ends.
    assert_eq!(one("select 1\nwith no data"), "SELECT\n    1\n\nwith no data");
    let sql = "create table t (a int)\nwith -- c\n x (a = 1);";
    assert!(!one(sql).contains(");\n"), "{}", one(sql));
    // Not if the statement is wrong or ignored, or if it is a template.
    for sql in ["select from", "-- renkov: ignore\nselect  1", "", "-- c", "@set x = 1"] {
        assert_eq!(one(sql), sql);
    }
    assert_eq!(one("select a from {{ ref('x') }}"), "SELECT\n    a\nFROM\n    {{ ref('x') }}");
    assert!(one("select a from t\n-- renkov: ignore\nwhere  b").ends_with("where  b"));
    assert!(one("select a from t where\n-- renkov: ignore\n  b\nlimit 1").ends_with("LIMIT 1;"));
}

#[test]
fn statements_without_semicolon() {
    let sql = "select * from foo\nexplain\nselect 1";
    assert_eq!(fmt(sql), "SELECT\n    *\nFROM\n    foo\n\nEXPLAIN\nSELECT\n    1");
}

#[test]
fn function_bodies() {
    assert_eq!(
        fmt("create function f() returns date\n-- c\nreturn date '2026-12-31'"),
        "CREATE FUNCTION f()\n    RETURNS DATE\n    -- c\n    RETURN DATE '2026-12-31'"
    );
    assert_eq!(
        fmt("create function f() returns int begin return 1; end"),
        "CREATE FUNCTION f()\n    RETURNS INT\n    BEGIN\n        RETURN 1;\n    END"
    );
    assert_eq!(
        fmt("with function f() returns int return 1 select f()"),
        "WITH\n    FUNCTION f()\n        RETURNS INT\n        RETURN 1\nSELECT\n    f()"
    );
    assert_eq!(
        fmt("create function f() returns int\n-- renkov: ignore\nbegin return   1; end;"),
        "CREATE FUNCTION f()\n    RETURNS INT\n    -- renkov: ignore\nbegin return   1; end;"
    );
}

#[test]
fn long_calls() {
    let long = |sql: &str| with(sql, &[("line-width", "40")]);
    // First the alias, then all arguments together, then each on its own line.
    assert_eq!(
        long("select max_by(col1, col2) as very_long_alias, 1"),
        "SELECT\n    max_by(col1, col2)\n        AS very_long_alias,\n    1"
    );
    assert_eq!(
        long("select max_by(first_column_x, second_column) very_long_alias, 1"),
        "SELECT\n    max_by(\n        first_column_x, second_column\n    ) AS very_long_alias,\n    1"
    );
    assert_eq!(
        long("select max_by(first_long_column, second_long_column)"),
        "SELECT\n    max_by(\n        first_long_column,\n        second_long_column\n    )"
    );
    // A call within the arguments.
    assert_eq!(
        long("select coalesce(max(a_column), 'unknown') x"),
        "SELECT\n    coalesce(max(a_column), 'unknown')\n        AS x"
    );
    assert_eq!(
        long("select coalesce(max(some_long_column), 'unknown') x"),
        "SELECT\n    coalesce(\n        max(some_long_column),\n        'unknown'\n    ) AS x"
    );
}

#[test]
fn long_between() {
    let long = |sql: &str| with(sql, &[("line-width", "40")]);
    assert_eq!(long("select a where dt between 1 and 2"), "SELECT\n    a\nWHERE\n    dt BETWEEN 1 AND 2");
    assert_eq!(
        long("select a where date_diff('day', created, sent) not between 1 and 2 and b"),
        "SELECT\n    a\nWHERE\n    date_diff('day', created, sent)\n        NOT BETWEEN 1 AND 2\n    AND b"
    );
    assert_eq!(
        long("select a where dt between date_format(a_day, '%Y') and '2026-12-28'"),
        "SELECT\n    a\nWHERE\n    dt\n        BETWEEN date_format(a_day, '%Y')\n        AND '2026-12-28'"
    );
}

#[test]
fn window_in_calculation() {
    let long = |sql: &str| with(sql, &[("line-width", "40")]);
    assert_eq!(
        long("select 100 * sum(price) / sum(sum(price)) over (partition by region) as pct"),
        "SELECT\n    100 * sum(price)\n        / sum(sum(price)) OVER (\n            PARTITION BY region\n        ) AS pct"
    );
}

#[test]
fn view_with_wrong_properties() {
    // This did not come to an end once.
    let sql = "create view a with x as select 1";
    assert_eq!(format(sql, &plain()).problems.len(), 1);
}

/// Tokens are left out or replaced by others. Formatting has to come to an end.
#[test]
#[ignore]
fn fuzz_tokens() {
    let text = std::fs::read_to_string(std::env::var("CORPUS").unwrap()).unwrap();
    let scripts: Vec<&str> = text.split('\0').filter(|s| s.len() < 2000).collect();
    let mut words: Vec<&str> = scripts.iter().flat_map(|s| s.split_whitespace()).filter(|w| w.len() < 20).collect();
    words.sort_unstable();
    words.dedup();
    let mut seed = 1usize;
    let mut random = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % n
    };
    for sql in &scripts {
        let lexed = lexer::lex(sql.as_bytes());
        for t in &lexed.tokens {
            for word in ["", "(", ")", "with", words[random(words.len())]] {
                let sql = format!("{} {word} {}", &sql[..t.start as usize], &sql[t.end as usize..]);
                let (send, done) = std::sync::mpsc::channel();
                let input = sql.clone();
                std::thread::spawn(move || send.send(format(&input, &plain())));
                let result = done.recv_timeout(std::time::Duration::from_secs(5));
                assert!(result.is_ok(), "{sql}");
            }
        }
    }
}

/// Directives in random places neither break anything nor touch ignored text.
/// CORPUS is a file with scripts separated by NUL, see tools/verify.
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
        for _ in 0..random(5) {
            let spaces: Vec<usize> = sql.match_indices([' ', '\n']).map(|(i, _)| i).collect();
            let word = ["ignore", "ignore-start", "ignore-end", "ignore-end"][random(4)];
            let own = format!("\n-- renkov: {word}\n");
            let c = [format!(" /* renkov: {word} */ "), format!(" -- renkov: {word}\n"), own.clone(), own.clone(), own.clone(), own];
            sql.insert_str(spaces[random(spaces.len())], &c[random(6)]);
        }
        let once = format(&sql, &plain());
        let twice = format(&once.text, &plain());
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
        for r in Formatter::new(sql.as_bytes(), &lexed, None, &plain()).regions() {
            let start = &lexed.comments[r.comment as usize];
            let end = r.last.map_or(r.end, |l| lexed.comments[l as usize].start as usize);
            assert!(once.text.contains(sql[start.end as usize..end].trim()), "round {round}\n{sql}\n---\n{}", once.text);
        }
        let at = random(sql.len());
        format_range(&sql, Some(at..at + 1), &plain());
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
    let r = format_range(sql, Some(at..at + 1), &plain());
    assert_eq!(r.text, "-- a\nselect  1 ;\n\n\n-- b\nSELECT\n    2; -- c\nselect  3");
}

#[test]
fn nesting_is_limited() {
    let nested = |n: usize| format!("select {}1{}", "(".repeat(n), ")".repeat(n));
    assert_eq!(format(&nested(100), &plain()).problems.len(), 0);
    assert_eq!(format(&nested(100_000), &plain()).problems[0].message, "nested too deeply");
}
