use crate::*;

/// The defaults, but without adding semicolons and error comments, so that they do not clutter the tests.
fn plain() -> Options {
    Options { add_semicolon: false, add_error_comments: false, ..Options::default() }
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

/// Every option changes its own part only; the defaults are in the golden files.
#[test]
fn break_options() {
    let check = |sql: &str, name: &str, value: &str, expected: &str| {
        let text = with(sql, &[(name, value)]);
        assert!(text.contains(expected), "{name}\n{text}");
        assert!(!with(sql, &[]).contains(expected), "{name} has no effect");
        assert_eq!(with(&text, &[(name, value)]), text, "{name} is not stable");
    };
    let off = |sql: &str, name: &str, expected: &str| check(sql, name, "false", expected);
    let on = |sql: &str, name: &str, expected: &str| check(sql, name, "true", expected);

    off("with a as (select 1), b as (select 2) select 1", "break-with", "WITH a AS (\n    SELECT\n        1\n),\nb AS (");
    off("select (select max(x) from t where a = 1)", "break-subqueries", "    (SELECT max(x) FROM t WHERE a = 1)");
    off("values (1, 2), (3, 4)", "break-values", "VALUES (1, 2), (3, 4)");
    on("select a from t group by a, b", "break-group-by", "GROUP BY\n    a,\n    b");
    on("select a from t order by a", "break-group-by", "ORDER BY\n    a");
    off("select a from t where a = 1 and b = 2", "break-conditions", "WHERE\n    a = 1 AND b = 2");
    off("select a from t join u on t.a = u.a and t.b = u.b", "break-conditions", "JOIN u ON t.a = u.a AND t.b = u.b");
    on("select a from t join u on t.a = u.a", "break-on", "    JOIN u ON\n        t.a = u.a");
    check("select a from t join u on t.a = u.a and b", "on-style", "leading", "    JOIN u\n        ON t.a = u.a\n        AND b");
    off("merge into t using u on a = b when matched then delete", "break-merge", "WHEN MATCHED THEN DELETE");
    off(
        &format!("create function f() returns int return g({})", "'aaaaaaaaaaaaaaaa', ".repeat(4) + "1"),
        "break-return",
        "    RETURN g(\n        'aa",
    );
    let long = "max_by(orders_archive.customer_full_name, orders_archive.created_at_timestamp)";
    on(&format!("select {long} as last_customer"), "break-arguments", "name,\n        orders_archive.created");
    off(
        "select max_by(orders.customer_name, orders.created_at) as name_of_the_customer_of_the_last_order",
        "break-alias",
        "\n    ) AS name_of",
    );
    off("update t set a = 1", "break-set", "UPDATE t\nSET a = 1");
    off("select a from t window w as (partition by a)", "break-set", "\nWINDOW w AS (");
    off("create table t (a bigint, b date)", "break-columns", "CREATE TABLE t (a BIGINT, b DATE)");
    off("create schema s with (a = 1)", "break-properties", "\nWITH (a = 1)");
    off("select a from t pivot (sum(a) for b in (1, 2))", "break-table-functions", "PIVOT (sum(a) FOR b IN (1, 2))");
    off("create function f() returns date return x", "break-functions", "FUNCTION f() RETURNS DATE RETURN x");
    off("create function f() returns date return x", "indent-functions", "f()\nRETURNS DATE\nRETURN x");
}

#[test]
fn subqueries_on_one_line_only_if_simple() {
    let sql = |s: &str| with(&format!("select a from t where a in ({s})"), &[("break-subqueries", "false")]);
    for simple in ["SELECT id FROM u", "SELECT id FROM u WHERE a = 1", "TABLE u"] {
        assert!(sql(simple).contains(&format!("a IN ({simple})")), "{}", sql(simple));
    }
    // The same layout as for other queries.
    for s in ["select id, b from u", "select id from u join v using (a)", "select id from u where a = 1 and b = 2",
        "select id from u group by 1", "select 1 union select 2",
        "select identifier_of_the_customer from the_other_catalog.schema.table_with_long_name"] {
        assert_eq!(sql(s), fmt(&format!("select a from t where a in ({s})")));
    }
}

#[test]
fn full_type_names() {
    assert_eq!(
        fmt("select int, t.int, \"int\", int(3), int '5', cast(a as row(int int, b int)), cast(a as map<int, array<int>>), double precision '1'"),
        "SELECT\n    int,\n    t.int,\n    \"int\",\n    int(3),\n    INTEGER '5',\n    cast(a AS ROW(int INTEGER, b INTEGER)),\n    \
         cast(a AS MAP(INTEGER, ARRAY(INTEGER))),\n    DOUBLE '1'"
    );
    // Also as the last token, where the semicolon is added.
    let last = |t: &str| format(&format!("alter table t alter column a set data type {t}"), &Options::default()).text;
    assert!(last("int").ends_with("TYPE INTEGER;"));
    assert!(last("double precision").ends_with("TYPE DOUBLE;"));
    assert!(last("array<int>").ends_with("TYPE ARRAY(INTEGER);"));
    // Precision is not added, and comments stay.
    let same = "SELECT\n    cast(a AS TIMESTAMP),\n    cast(a AS DECIMAL),\n    cast(a AS DOUBLE /* c */ PRECISION),\n    \
                cast(a AS ARRAY(/* c */ INTEGER)),\n    cast(a AS TIMESTAMP(3) WITHOUT TIME ZONE)";
    assert_eq!(fmt(same), same);
    assert!(with("select cast(a as int), cast(a as INT)", &[("type-case", "preserve")]).contains("integer),\n    cast(a AS INTEGER"));
    let off = "SELECT\n    cast(a AS ARRAY<INT>),\n    cast(a AS DOUBLE PRECISION)";
    assert_eq!(with(off, &[("full-type-names", "false")]), off);
}

/// An item of a filled list goes to the next line as a whole. It is only broken if it does
/// not even fit there, and then nothing else is on its lines.
#[test]
fn filled_lists_keep_items_together() {
    let items = [
        "('value')", "f(a, 1)", "ROW(1, 2, 3)", "((1 + 2) * 3)", "cast(a AS VARCHAR)", "1 + 2", "coalesce(a, f(b))",
        "ARRAY[1, 2]", "('v', 2)", "date_trunc('day', created_at)",
    ];
    let list = items.join(", ");
    let long = "f('a text that is too long', 'for a single line')";
    let fill = "\n-- renkov: wrap fill\n";
    let (on, off) = (("break-lists", "true"), ("break-lists", "false"));
    let queries = [
        (format!("values{fill}{list}"), on),
        (format!("select a in ({fill}{list})"), on),
        (format!("select a in ({list})"), off),
        (format!("select array[{fill}{list}]"), on),
        (format!("select array[{list}]"), off),
        (format!("select a from t group by{fill}{list}"), on),
        (format!("select a from t group by {list}"), off),
        (format!("select a from t order by {list}"), off),
        (format!("select a in ({fill}1, ({list}), 2)"), off),
        (format!("values\n-- renkov: wrap 4\n{list}"), on),
        (format!("select a in (\n-- renkov: wrap 3\n{list})"), on),
    ];
    for (sql, lists) in &queries {
        for width in 45..130 {
            let options = [("line-width", &*width.to_string()), *lists];
            let text = with(sql, &options);
            assert_eq!(with(&text, &options), text, "not stable");
            for item in items {
                assert!(text.contains(item), "{width}: {item} is broken\n{text}");
            }
            let columns = sql.contains("wrap 4") || sql.contains("wrap 3");
            assert!(columns || text.lines().all(|l| l.len() <= width), "{width}\n{text}");
        }
    }
    assert_eq!(
        with(&format!("select a in (1, {long}, 2, 3)"), &[off, ("line-width", "40")]),
        "SELECT\n    a IN (\n        1,\n        f(\n            'a text that is too long',\n            \
         'for a single line'\n        ),\n        2, 3\n    )"
    );
}

/// Branches of CASE that do not fit break in front of THEN; the value stays behind it.
#[test]
fn long_case_branches() {
    let (mid, long) = (format!("'{}'", "m".repeat(40)), format!("'{}'", "x".repeat(90)));
    let case = |case: &str, options: &[(&str, &str)]| {
        let text = with(&format!("select {case} end"), options);
        text.strip_prefix("SELECT\n    CASE").and_then(|t| t.strip_suffix("\n    END")).unwrap().to_owned()
    };
    let (aligned, trailing) = ([("then-style", "aligned")], [("then-style", "trailing")]);
    let short = "case when f(a, 1) then g(a, 2) else 3";
    assert_eq!(case(short, &[]), "\n        WHEN f(a, 1) THEN g(a, 2)\n        ELSE 3");
    assert_eq!(case(short, &[("break-then", "true")]), "\n        WHEN f(a, 1)\n            THEN g(a, 2)\n        ELSE 3");
    let call = |name: &str, level: usize| {
        let indent = " ".repeat(4 * level);
        format!("{name}(\n{indent}    a,\n{indent}    {long}\n{indent})")
    };
    for start in ["", " x"] {
        let sql = format!("case{start} when f(a, {mid}) then g(a, {mid}) else g(b, {mid})");
        let (when, otherwise) = (format!("{start}\n        WHEN f(a, {mid})"), format!("\n        ELSE g(b, {mid})"));
        assert_eq!(case(&sql, &[]), format!("{when}\n            THEN g(a, {mid}){otherwise}"));
        assert_eq!(case(&sql, &aligned), format!("{when}\n        THEN g(a, {mid}){otherwise}"));
        let below = otherwise.replace("ELSE ", "ELSE\n            ");
        assert_eq!(case(&sql, &trailing), format!("{when} THEN\n            g(a, {mid}){below}"));
        let sql = format!("case{start} when f(a, {long}) then g(a, {long}) else h(a, {long})");
        let when = format!("{start}\n        WHEN {}", call("f", 2));
        let otherwise = format!("\n        ELSE {}", call("h", 2));
        let closing = [("break-closing-then", "true")];
        assert_eq!(case(&sql, &[]), format!("{when} THEN {}{otherwise}", call("g", 2)));
        assert_eq!(case(&sql, &aligned), format!("{when} THEN {}{otherwise}", call("g", 2)));
        assert_eq!(case(&sql, &closing), format!("{when}\n            THEN {}{otherwise}", call("g", 3)));
        assert_eq!(
            case(&sql, &trailing),
            format!("{when} THEN\n            {}\n        ELSE\n            {}", call("g", 3), call("h", 3))
        );
    }
    // Several conditions go below WHEN.
    let sql = format!("case when b and f(a, {long}) then 1");
    let when = format!("\n        WHEN\n            b\n            AND {}", call("f", 3));
    assert_eq!(case(&sql, &[]), format!("{when}\n            THEN 1"));
    assert_eq!(case(&sql, &aligned), format!("{when}\n        THEN 1"));
    assert_eq!(case(&sql, &trailing), format!("{when}\n        THEN\n            1"));
}

/// If one branch does not fit, all branches of the same CASE break in front of THEN.
#[test]
fn branches_break_together() {
    let long = format!("'{}'", "m".repeat(58));
    let one = [("break-all-then", "false")];
    let sql = format!("select case when a then 1 when f({long}) then 2 when b then 3 else 4 end");
    let expected = format!(
        "SELECT\n    CASE\n        WHEN a\n            THEN 1\n        WHEN f({long})\n            THEN 2\n        \
         WHEN b\n            THEN 3\n        ELSE 4\n    END"
    );
    assert_eq!(fmt(&sql), expected);
    assert_eq!(fmt(&expected), expected);
    let off = with(&sql, &one);
    assert!(off.contains("WHEN a THEN 1\n") && off.contains(")\n            THEN 2\n") && off.contains("WHEN b THEN 3\n"), "{off}");
    let trailing = with(&sql, &[("then-style", "trailing")]);
    assert!(trailing.contains("WHEN a THEN\n            1\n") && trailing.contains("ELSE\n            4\n"), "{trailing}");
    // A long ELSE is no branch with THEN.
    let text = fmt(&format!("select case when a then 1 else f({long}, {long}) end"));
    assert!(text.contains("WHEN a THEN 1\n"), "{text}");
    // Every CASE decides on its own. One on several lines does not fit on one.
    let text = fmt(&format!("select case when a then 1 else case when b then 2 when f({long}) then 3 end end"));
    assert!(text.contains("WHEN a THEN 1\n") && text.contains("WHEN b\n"), "{text}");
    let text = fmt("select case when a then case when b then 2 end when c then 3 end");
    assert!(text.contains("WHEN b THEN 2\n") && text.contains("WHEN c\n"), "{text}");
    // Neither a comment behind the value nor a branch that is ignored counts.
    let text = fmt("select case when a then 1 -- x\nwhen b then 2 end");
    assert!(text.contains("WHEN a THEN 1 -- x\n") && text.contains("WHEN b THEN 2\n"), "{text}");
    let text = fmt(&format!("select case\n-- renkov: ignore\nwhen  f({long}) then  1\nwhen b then 2 end"));
    assert!(text.contains("when  f(") && text.contains("then  1\n") && text.contains("WHEN b THEN 2\n"), "{text}");
}

/// `) THEN` stays together, and does not make other branches break.
#[test]
fn closing_parenthesis_and_then() {
    let long = format!("'{}'", "m".repeat(70));
    let closed = format!("WHEN f(\n            {long}\n        ) THEN 2");
    let text = fmt(&format!("select case when a then 1 when f({long}) then 2 else 3 end"));
    assert_eq!(text, format!("SELECT\n    CASE\n        WHEN a THEN 1\n        {closed}\n        ELSE 3\n    END"));
    // Another one breaks: all do except for this one.
    let text = fmt(&format!("select case when a then 1 when f({long}) then 2 when b then {long} end"));
    assert!(text.contains("WHEN a\n") && text.contains(&closed) && text.contains("WHEN b\n"), "{text}");
    assert_eq!(fmt(&text), text);
    // The whole condition in parentheses, but not the last of several ones.
    let conditions = "status = 'canceled' and refund_amount > 0 and canceled_at is not null and region = 'KR'";
    let text = fmt(&format!("select case when a then 1 when ({conditions}) then 2 end"));
    assert!(text.contains("WHEN a THEN 1\n") && text.contains("WHEN (\n            status") && text.contains("\n        ) THEN 2\n"), "{text}");
    let text = fmt(&format!("select case when a then 1 when b and ({conditions}) then 2 end"));
    assert!(text.contains("WHEN a\n") && text.contains("\n            )\n            THEN 2\n"), "{text}");
    // It has to fit, unless it does not on the next line either.
    let end = format!(") > '{}'", "x".repeat(65));
    let text = fmt(&format!("select case when f({long}{end} then 2 end"));
    assert!(text.contains(&format!("\n        {end}\n            THEN 2")), "{text}");
    let text = fmt(&format!("select case when f({long}) -- x\n then 2 end"));
    assert!(text.contains(") -- x\n            THEN 2"), "{text}");
}

#[test]
fn on_with_parentheses() {
    let conditions = "t.customer_id = u.customer_id and t.region = u.region and t.deleted_at is null";
    let lines = conditions.replace("and", "AND").replace("is null", "IS NULL").replace(" AND", "\n        AND");
    let expected = format!("SELECT\n    a\nFROM\n    t\n    JOIN u ON (\n        {lines}\n    )");
    assert_eq!(fmt(&format!("select a from t join u on ({conditions})")), expected);
    assert_eq!(fmt(&expected), expected);
    let text = fmt(&format!("select a from t join u on ({conditions}) or b"));
    assert!(text.contains("JOIN u ON\n        (\n"), "{text}");
    assert!(fmt("select a from t join u on (a = b and c)").ends_with("JOIN u ON (a = b AND c)"));
    let text = with("select a from t join u on (a = b and c)", &[("break-on", "true")]);
    assert!(text.ends_with("JOIN u ON\n        (a = b AND c)"), "{text}");
}

#[test]
fn long_calculations() {
    let name = |c: char| c.to_string().repeat(20);
    let [a, b, c, d] = ['a', 'b', 'c', 'd'].map(name);
    let one = |sql: &str| fmt(&format!("select {sql}")).strip_prefix("SELECT\n    ").unwrap().to_owned();
    assert_eq!(one(&format!("{a} + {b} - {c}")), format!("{a} + {b} - {c}"));
    assert_eq!(one(&format!("{a}+{b}-{c}||{d} x")), format!("{a}\n        + {b}\n        - {c}\n        || {d}\n        AS x"));
    // Products stay together if they fit.
    assert_eq!(one(&format!("{a} * {b} + {c} / {d}")), format!("{a} * {b}\n        + {c} / {d}"));
    let text = one(&format!("{a} * {b} / {c} * {d} + 1 > 2"));
    assert_eq!(text, format!("{a}\n        * {b}\n        / {c}\n        * {d}\n        + 1\n        > 2"));
    // The parts of a call are no operands, and CASE is on several lines anyway.
    let text = one(&format!("100 * sum(case when a then 1 end) / count(*)"));
    assert!(text.starts_with("100 * sum(\n") && text.ends_with(") / count(*)"), "{text}");
    let text = one(&format!("f({a}, {b}, {c}, {d}, 1) - 1"));
    assert!(text.ends_with("\n    ) - 1"), "{text}");
    let text = with(&format!("select {a} + {b} + {c} + {d}"), &[("break-operators", "false")]);
    assert_eq!(text, format!("SELECT\n    {a} + {b} + {c}\n        + {d}"));
}

#[test]
fn parentheses_stay_as_they_are() {
    for sql in ["a OR b AND c", "a OR (b AND c)", "(a AND b)", "((a)) OR NOT (b)", "CASE\n        WHEN (a AND b) THEN 1\n        WHEN a AND b THEN 2\n    END"] {
        let sql = format!("SELECT\n    {sql}");
        assert_eq!(fmt(&sql), sql);
    }
}

/// The arguments of functions can have a layout as well.
#[test]
fn wrap_comments_in_calls() {
    let sql = "SELECT\n    f(\n        -- renkov: wrap 2\n        a, b,\n        g(c, d, e)\n    ),\n    \
               array_agg(\n        -- renkov: wrap 1\n        DISTINCT a,\n        b\n        ORDER BY c, d\n    ),\n    \
               json_object(\n        -- renkov: wrap fill\n        'a': 1, 'b': 2\n        NULL ON NULL\n    ),\n    \
               ROW(\n        -- renkov: wrap 2\n        1, 2,\n        3\n    ),\n    \
               (\n        -- renkov: wrap 2\n        1, 2,\n        3\n    ),\n    \
               f(\n        -- renkov: wrap keep\n  a   => 1,\n   b=>2\n    ),\n    \
               cast(\n        -- renkov: wrap 2\n        a AS DATE\n    ),\n    \
               f(\n        -- renkov: list 2\n        a,\n        b\n    )";
    assert_eq!(fmt(sql), sql);
    assert_eq!(with(sql, &[("break-arguments", "true"), ("break-lists", "false")]), sql);
}

/// Chains of AND and OR can have a layout like lists.
#[test]
fn wrap_comments_in_conditions() {
    let two = |level: usize| {
        let indent = " ".repeat(4 * level);
        format!("{indent}-- renkov: wrap 2\n{indent}a = 1       AND b BETWEEN 1 AND 2\n{indent}AND ccc = 3 AND d = 4\n{indent}AND e")
    };
    let (one, three) = (two(1), two(3));
    let texts = [
        format!("SELECT\n    a\nFROM\n    t\nWHERE\n{one}\nHAVING\n{one}"),
        format!("SELECT\n    a\nFROM\n    t\n    JOIN u ON\n{}\n    JOIN v ON v.a = u.a", two(2)),
        format!("SELECT\n    a\nFROM\n    t\nWHERE\n    x\n    OR (\n{}\n    )", two(2)),
        format!("SELECT\n    CASE\n        WHEN\n{three}\n            THEN 1\n    END,\n    sum(a) FILTER (\n        WHERE\n{three}\n    )"),
        "SELECT\n    a\nFROM\n    t\nWHERE\n    -- renkov: wrap fill\n    a = 1 AND b = 2 AND c = 3".to_owned(),
        "SELECT\n    a\nFROM\n    t\nWHERE\n    -- renkov: wrap keep\n  a =   1 and b\n     and c".to_owned(),
        // The operands of OR are counted, and AND in them is not.
        "SELECT\n    a\nFROM\n    t\nWHERE\n    -- renkov: wrap 2\n    a AND b OR c AND d\n    OR e".to_owned(),
        // A comment ends the line.
        "SELECT\n    a\nFROM\n    t\nWHERE\n    -- renkov: wrap 2\n    a -- x\n    AND b AND c\n    -- y\n    AND d AND e".to_owned(),
        // It belongs to the arguments here.
        "SELECT\n    f(\n        -- renkov: wrap 2\n        a AND b AND c, d,\n        e\n    )".to_owned(),
    ];
    for sql in &texts {
        assert_eq!(&fmt(sql), sql);
    }
    for sql in &texts[..4] {
        let options = ["break-conditions", "break-when", "break-parentheses"].map(|o| (o, "false"));
        assert_eq!(&with(sql, &options), sql);
    }
    let text = fmt(&format!("select a from t where\n-- renkov: wrap fill\n{}z", "a = 1 and b = 2 and ".repeat(9)));
    assert!(text.lines().all(|l| l.len() <= 80) && text.lines().count() < 11, "{text}");
}

#[test]
fn conditions_of_when_and_others() {
    let long = "status = 'paid' and amount > 10000 and region = 'KR' and shipped_at is not null";
    let lines = |indent: &str| {
        ["status = 'paid'", "AND amount > 10000", "AND region = 'KR'", "AND shipped_at IS NOT NULL"]
            .map(|l| format!("{indent}{l}\n"))
            .concat()
    };
    let when = format!("select case when {long} then 1 when a and b then 2 end");
    assert_eq!(
        fmt(&when),
        format!("SELECT\n    CASE\n        WHEN\n{}            THEN 1\n        WHEN a AND b\n            THEN 2\n    END", lines("            "))
    );
    let off = with(&when, &[("break-when", "false")]);
    assert!(off.contains("WHEN status = 'paid'\n            AND amount") && off.contains("NULL\n            THEN 1"), "{off}");
    let then = with(&when, &[("break-then", "true")]);
    assert!(then.contains("WHEN a AND b\n            THEN 2"), "{then}");
    assert!(fmt(&format!("select sum(a) filter (where {long})")).contains(&format!("WHERE\n{}    )", lines("            "))));
    let body = format!("create function f() returns date begin if {long} then return 1; elseif a then return 2; end if; end");
    assert!(fmt(&body).contains(&format!("IF\n{}        THEN\n            RETURN 1;\n        ELSEIF a THEN\n", lines("            "))));
    let merge = format!("merge into t using s on a = b when matched and {long} then delete");
    assert!(fmt(&merge).ends_with("IS NOT NULL\nTHEN\n    DELETE"), "{}", fmt(&merge));
    let sql = format!("select 1 from t where a or ({long})");
    assert!(fmt(&sql).ends_with(&format!("OR (\n{}    )", lines("        "))));
    let off = with(&sql, &[("break-parentheses", "false")]);
    assert!(off.contains("OR (status = 'paid'\n        AND amount") && off.ends_with("IS NOT NULL)"), "{off}");
    assert_eq!(with(&off, &[("break-parentheses", "false")]), off);
}

#[test]
fn standard_operators() {
    let sql = "select a != 1, a != all (select 1), '!=', \"!=\" /* != */";
    let text = fmt(sql);
    assert!(text.contains("a <> 1,") && text.contains("a <> ALL (") && text.ends_with("'!=',\n    \"!=\" /* != */"), "{text}");
    assert!(with(sql, &[("standard-operators", "false")]).contains("a != 1"));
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
        let text = fmt(&format!("select 1 from t where x in (\n-- renkov: wrap {style}\n{sql}) and y in (1,2)"));
        text[text.find("wrap ").unwrap()..].to_owned()
    };
    let items = "'a','bb','ccc',\n 'dd','e'";
    assert_eq!(
        list("2", items),
        "wrap 2\n        'a',   'bb',\n        'ccc', 'dd',\n        'e'\n    )\n    AND y IN (1, 2)"
    );
    assert_eq!(list("fill", items), "wrap fill\n        'a', 'bb', 'ccc', 'dd', 'e'\n    )\n    AND y IN (1, 2)");
    assert_eq!(list("1", "1, 2"), "wrap 1\n        1,\n        2\n    )\n    AND y IN (1, 2)");
    assert_eq!(
        list("keep", "'a','bb',\n     'ccc'-- c\n"),
        "wrap keep\n'a','bb',\n     'ccc' -- c\n    )\n    AND y IN (1, 2)"
    );
    let numbers = format!("{}1", "1000, ".repeat(40));
    assert!(list("fill", &numbers).starts_with(&format!("wrap fill\n        {}\n", ["1000,"; 12].join(" "))));

    let clause = |style: &str| {
        let text = fmt(&format!("select 1 from t group by /* c */ -- d\n -- renkov: wrap {style}\n a,b,\n  c limit 1"));
        text[text.find("wrap ").unwrap()..].to_owned()
    };
    assert_eq!(clause("2"), "wrap 2\n    a, b,\n    c\nLIMIT 1");
    assert_eq!(clause("fill"), "wrap fill\n    a, b, c\nLIMIT 1");
    assert_eq!(clause("keep"), "wrap keep\n a,b,\n  c\nLIMIT 1");
    // An item with a comment ends the line.
    assert_eq!(clause("3\n x, y -- z\n,"), "wrap 3\n    x, y, -- z\n    a, b, c\nLIMIT 1");
    // Without the option all lists are filled.
    let long = format!("select 1 from t group by {}1 order by {}1", "a, ".repeat(60), "b, ".repeat(60));
    let filled = with(&long, &[("break-lists", "false")]);
    assert!(filled.contains("GROUP BY\n    a, a, a,") && filled.contains("ORDER BY\n    b, b, b,"));
    assert_eq!(filled, with(&filled, &[("break-lists", "false")]));
    // Inner lists have their own layout, except in lists that are kept.
    assert!(list("1", "f(array[1,2]),2").starts_with("wrap 1\n        f(ARRAY[1, 2]),\n        2\n"));
    assert!(list("keep", "f(array[1,2]),2").starts_with("wrap keep\nf(array[1,2]),2\n"));
    // `ignore` comes first.
    let sql = "-- renkov: ignore\nselect 1 group by\n-- renkov: wrap 2\n1,2,3";
    assert_eq!(fmt(sql), sql);
    // Only a comment on its own line counts.
    assert!(fmt("select a in ( -- renkov: wrap 2\n 1, 2)").contains("        1,\n        2\n"));
}

#[test]
fn missing_semicolons() {
    let one = |sql: &str| format(sql, &Options { add_error_comments: false, ..Options::default() }).text;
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
        "CREATE FUNCTION f()\n    RETURNS INTEGER\n    BEGIN\n        RETURN 1;\n    END"
    );
    assert_eq!(
        fmt("with function f() returns int return 1 select f()"),
        "WITH\n    FUNCTION f()\n        RETURNS INTEGER\n        RETURN 1\nSELECT\n    f()"
    );
    assert_eq!(
        fmt("create function f() returns int\n-- renkov: ignore\nbegin return   1; end;"),
        "CREATE FUNCTION f()\n    RETURNS INTEGER\n    -- renkov: ignore\nbegin return   1; end;"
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
        "SELECT\n    100\n        * sum(price)\n        / sum(sum(price)) OVER (\n            PARTITION BY region\n        ) AS pct"
    );
}

#[test]
fn view_with_wrong_properties() {
    // Must not loop forever.
    let sql = "create view a with x as select 1";
    assert_eq!(format(sql, &plain()).problems.len(), 1);
}

/// The scripts for the tests below: the statements in testdata, or those of the file CORPUS,
/// which are separated by NUL (see tools/verify).
fn corpus() -> Vec<String> {
    if let Ok(path) = std::env::var("CORPUS") {
        return std::fs::read_to_string(path).unwrap().split('\0').map(str::to_owned).collect();
    }
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata");
    let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    let files = files.iter().filter(|p| p.to_str().unwrap().ends_with(".in.sql"));
    let text = files.map(|p| std::fs::read_to_string(p).unwrap().replace("\r\n", "\n") + "\n");
    // Not at every semicolon, because functions contain some as well.
    text.flat_map(|t| t.split(";\n\n").filter(|s| s.contains(' ')).map(str::to_owned).collect::<Vec<_>>()).collect()
}

/// Tokens are left out or replaced by others. Formatting has to come to an end.
#[test]
fn fuzz_tokens() {
    let text = corpus();
    let scripts: Vec<&str> = text.iter().map(String::as_str).filter(|s| s.len() < 2000).collect();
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
#[test]
fn fuzz_directives() {
    let scripts = corpus();
    // For example OPTIONS="break-with=false break-on=true"
    // The tokens are compared, so types keep their names.
    let mut opts = Options { full_type_names: false, ..plain() };
    for option in std::env::var("OPTIONS").unwrap_or_default().split_whitespace() {
        let (name, value) = option.split_once('=').unwrap();
        opts.set(name, value).unwrap();
    }
    let rounds = if std::env::var_os("CORPUS").is_some() { 20000 } else { 3000 };
    let mut seed = 1u64;
    let mut random = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    for round in 0..rounds {
        let mut sql = String::new();
        for _ in 0..3 {
            sql += &scripts[random(scripts.len())];
            sql += [";\n", "\n;", ";", ";\n\n"][random(4)];
        }
        for _ in 0..random(4) {
            let lines: Vec<usize> = sql.match_indices([' ', '\n']).map(|(i, _)| i).collect();
            let style = ["1", "2", "3", "fill", "keep"][random(5)];
            sql.insert_str(lines[random(lines.len())], &format!("\n-- renkov: wrap {style}\n"));
        }
        for _ in 0..random(5) {
            let spaces: Vec<usize> = sql.match_indices([' ', '\n']).map(|(i, _)| i).collect();
            let word = ["ignore", "ignore-start", "ignore-end", "ignore-end"][random(4)];
            let own = format!("\n-- renkov: {word}\n");
            let c = [format!(" /* renkov: {word} */ "), format!(" -- renkov: {word}\n"), own.clone(), own.clone(), own.clone(), own];
            sql.insert_str(spaces[random(spaces.len())], &c[random(6)]);
        }
        let once = format(&sql, &opts);
        let twice = format(&once.text, &opts);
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
            text.filter(|t| t != "as").map(|t| t.replace("!=", "<>")).collect::<Vec<_>>()
        };
        assert_eq!(words(&sql, &lexed), words(&once.text, &new), "round {round}\n{sql}");
        for r in Formatter::new(sql.as_bytes(), &lexed, None, &opts).regions() {
            let start = &lexed.comments[r.comment as usize];
            let end = r.last.map_or(r.end, |l| lexed.comments[l as usize].start as usize);
            assert!(once.text.contains(sql[start.end as usize..end].trim()), "round {round}\n{sql}\n---\n{}", once.text);
        }
        let at = random(sql.len());
        format_range(&sql, Some(at..at + 1), &opts);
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

/// Rules that hold everywhere: types stay whole, long statements continue on the next line,
/// and `AS` is not hidden at the end of a broken expression.
#[test]
fn consistent_continuations() {
    let (name, text) = ("long_catalog_name.long_schema_name.long_table_name", format!("'{}'", "x".repeat(60)));
    let check = |sql: String, expected: String| {
        assert_eq!(fmt(&sql), expected);
        assert_eq!(fmt(&expected), expected);
    };
    check(
        format!("create table t (a decimal(38,0) not null comment {text} with (p = 1), b timestamp(3) comment 'x')"),
        format!("CREATE TABLE t (\n    a DECIMAL(38, 0) NOT NULL\n        COMMENT {text}\n        WITH (p = 1),\n    b TIMESTAMP(3) COMMENT 'x'\n)"),
    );
    check(
        format!("alter table {name} rename column long_column_name to other_name"),
        format!("ALTER TABLE {name}\n    RENAME COLUMN long_column_name TO other_name"),
    );
    check(format!("comment on table {name} is {text}"), format!("COMMENT ON TABLE {name}\n    IS {text}"));
    check(format!("set session long_property_name = {text}"), format!("SET SESSION\n    long_property_name = {text}"));
    check(
        format!("select a = {text} and b = 1000 x, cast(a = {text} or bcdefg as varchar(9)) y, a = f({text}, {text}) and b z"),
        format!(
            "SELECT\n    a = {text}\n        AND b = 1000\n        AS x,\n    cast(\n        a = {text}\n            OR bcdefg\n            \
             AS VARCHAR(9)\n    ) AS y,\n    a = f(\n        {text},\n        {text}\n    )\n        AND b\n        AS z"
        ),
    );
    check("values 1".into(), "VALUES\n    1".into());
}

/// A comment that moves can move others, so that formatting settles only after some rounds.
#[test]
fn moved_comments_settle() {
    let off = [("break-parentheses", "false")];
    let once = with("select ((b = 1 or -- k\nnot g\n-- k\n)) x", &off);
    assert_eq!(once, "SELECT\n    (\n        (b = 1 OR NOT g) -- k\n        -- k\n    ) AS x");
    assert_eq!(with(&once, &off), once);
}

/// What templates stand for is unknown: their text stays as it is, no `AS` is added behind
/// `{% else %}`, and commas stay on their side of the tags.
#[test]
fn templates_keep_their_meaning() {
    assert_eq!(
        fmt("select {{ MyMacro }}(a), Fn_${Env}(b), cast(c as ${Type}), Fn(d)"),
        "SELECT\n    {{ MyMacro }}(a),\n    Fn_${Env}(b),\n    cast(c AS ${Type}),\n    fn(d)"
    );
    assert_eq!(
        fmt("select * from {% if x %} a {% else %} b {% endif %}"),
        "SELECT\n    *\nFROM\n    {% if x %} a {% else %} b {% endif %}"
    );
    let trailing = "SELECT\n    a,\n    {% if x %}\n    b,\n    {% endif %}\n    c\nFROM\n    t";
    let leading = "SELECT\n    a\n    {% if x %}\n    , b\n    {% endif %}\n    , c\nFROM\n    t";
    for sql in [trailing, leading] {
        for options in [&[][..], &[("comma-style", "leading")]] {
            assert_eq!(with(sql, options), sql);
        }
    }
    assert_eq!(
        fmt("select f(a\n{% if x %}, b {% endif %}\n) from t"),
        "SELECT\n    f(a {% if x %}, b {% endif %})\nFROM\n    t"
    );
}

#[test]
fn closing_tags_line_up() {
    let sql = "\
WITH
    a AS (
        SELECT
            f(
                1
                {% for i in y %}
                , {{ i }}
                {% endfor %}
            )
            {% if x %}
            , 2
            {% elif y %}
            , 3
            {%- else -%}
            , 4
            {% endif %}
    )
    {% if y %}
    , b AS (
        SELECT
            1
    )
    {% endif %}
SELECT
    a
FROM
    a
    {% if y %}
    JOIN b ON
        a.x = b.x
        {% if z %}
        AND a.y IN (
            1
            {% if z %}
            , 2
            {% endif %}
        )
        {% endif %}
    {% endif %}
{% if x %}
WHERE
    a = 1
    {% if y %}
    AND b = 2
    {% endif %}
{% endif %}
GROUP BY
    1
    {% if x %}
    , 2
    {% endif %}
ORDER BY
    1
    {% if x %}
    , 2
    {% endif %}";
    assert_eq!(fmt(sql), sql);
    let left = sql.lines().map(str::trim_start).collect::<Vec<_>>().join("\n");
    assert_eq!(fmt(&left), sql);
    assert_eq!(with(&left, &[("add-semicolon", "true")]), sql);
    // Tags around statements stay at the margin.
    let around = "{% macro m() %}\nSELECT\n    a\nFROM\n    t\n{% endmacro %}";
    assert_eq!(fmt("{% macro m() %}\nselect a from t\n    {% endmacro %}"), around);
}

#[test]
fn comments_stay_with_their_part() {
    let joins = "SELECT\n    *\nFROM\n    a\n    JOIN b ON -- b\n        a.x = b.x -- x\n    JOIN c ON a.y = c.y -- c";
    assert_eq!(fmt("select * from a join b -- b\n on a.x = b.x -- x\n join c on a.y = c.y -- c"), joins);
    assert_eq!(fmt(joins), joins);
    let leading = "SELECT\n    a -- a\n    -- b\n    , b\n    /* c */\n    , c";
    assert_eq!(with("select a, -- a\n-- b\nb,\n/* c */\nc", &[("comma-style", "leading")]), leading);
    assert_eq!(with(leading, &[("comma-style", "leading")]), leading);
    let ignored = "SELECT\n    a,\n    -- renkov: ignore\nb  +  c\n    , d";
    assert_eq!(with("select a,\n-- renkov: ignore\nb  +  c, d", &[("comma-style", "leading")]), ignored);
    // The comment belongs to the first statement, also once that has its semicolon.
    let two = "SELECT\n    1;\n\n    -- c\n\nSELECT\n    2;";
    let options = Options::default();
    assert_eq!(format("select 1\n\n  -- c\n\nselect 2", &options).text, two);
    assert_eq!(format(two, &options).text, two);
}

#[test]
fn ignored_from_within_a_line() {
    for sql in ["/* renkov: ignore-start */  select   1", "/* renkov: ignore-start */ select   1 /* renkov: ignore-end */"] {
        assert_eq!(fmt(sql), sql);
        assert_eq!(fmt(&format!("select 0;\n{sql}")), format!("SELECT\n    0;\n\n{sql}"));
    }
    assert_eq!(fmt("select 1;\n{% endif %} {% endif %}"), "SELECT\n    1;\n{% endif %} {% endif %}");
}

#[test]
fn brackets_on_continued_lines() {
    let long = |sql: &str| with(sql, &[("line-width", "30")]);
    assert_eq!(
        long("select a where first_column || second_column || c in (select 1)"),
        "SELECT\n    a\nWHERE\n    first_column\n        || second_column\n        || c IN (\n            SELECT\n                1\n        )"
    );
    assert_eq!(
        with("create table t (a array<row(first_column int, b int)>)", &[("line-width", "30"), ("full-type-names", "false")]),
        "CREATE TABLE t (\n    a ARRAY<\n        ROW(\n            first_column INT,\n            b INT\n        )\n    >\n)"
    );
}

#[test]
fn long_roles_and_merge_target() {
    let long = |sql: &str| with(sql, &[("line-width", "30")]);
    assert_eq!(
        long("grant a to user first_user, role second_role, c"),
        "GRANT a\n    TO USER first_user,\n    ROLE second_role, c"
    );
    assert!(long("merge into some_long_table_name as target using s on a = b when matched then delete")
        .starts_with("MERGE INTO some_long_table_name\n    AS target\nUSING s"));
}

#[test]
fn empty_line_above_last_comments() {
    let query = "SELECT\n    a\nFROM\n    t\nWHERE\n    a = 1";
    let tails = ["\n\n-- c", "\n\n/* c */", "\n\n-- c\n-- d\n\n-- e\n", ";\n\n-- c", "\n\n-- c\n;", "\n\n-- c\n;\n\n-- d", " -- c\n\n-- d"];
    for tail in tails {
        assert_eq!(fmt(&format!("select a from t where a = 1{tail}")), format!("{query}{tail}"));
    }
    assert_eq!(fmt("select a from t where a = 1\n\n    -- c\n\n    -- d"), format!("{query}\n\n    -- c\n\n    -- d"));
}

#[test]
fn indented_last_comments_stay_indented() {
    let on = Options { add_semicolon: true, ..plain() };
    for query in ["SELECT\n    a\nFROM\n    t", "SELECT\n    a\nFROM\n    t\nWHERE\n    a = 1", "SELECT\n    a\nFROM\n    t\nLIMIT 1"] {
        for tail in ["\n    -- c", "\n    /* c */\n", "\n    -- c\n    -- d", "\n\n    -- c", "\n    -- c\n-- d", "\n-- c", " -- c\n    -- d"] {
            let sql = format!("{query}{tail}");
            let closed = format!("{query};{tail}");
            assert_eq!(fmt(&sql), sql);
            assert_eq!(fmt(&closed), closed);
            assert_eq!(format(&sql, &on).text, closed);
            assert_eq!(format(&closed, &on).text, closed);
        }
        for before in ["\n    -- c\n;", "\n\n    -- c\n;"] {
            let sql = format!("{query}{before}");
            assert_eq!(fmt(&sql), sql);
            assert_eq!(format(&sql, &on).text, sql);
        }
        let tags = "SELECT\n    a\nFROM\n    t\n{% if x %}\nLIMIT 1\n{% endif %}\n    -- c";
        assert_eq!(format(tags, &on).text, tags);
        // What is not deeper than the next statement belongs to that one.
        let two = format!("{query};\n    -- c\n\n-- d\n{query};");
        assert_eq!(fmt(&two), two);
    }
}

#[test]
fn nested_parentheses_around_queries() {
    for sql in ["select exists ((select 1))", "insert into t ((select 1))", "select exists (((select 1) union (select 2)))"] {
        assert!(format(sql, &plain()).problems.is_empty(), "{sql}");
    }
}

/// Like `plain`, but with comments for errors.
fn errors() -> Options {
    Options { add_error_comments: true, ..plain() }
}

/// Formats and checks that each error comment names the line and column of the token that
/// the problem is about, and that formatting again changes nothing.
fn fmt_errors(sql: &str) -> String {
    let r = format(sql, &errors());
    for p in &r.problems {
        let before = &r.text[..p.formatted_start];
        let line = before.matches('\n').count() + 1;
        let column = before.chars().rev().take_while(|c| *c != '\n').count() + 1;
        assert!(before.contains(&format!("-- [renkov error] {line}:{column} ")), "{line}:{column}\n{}", r.text);
        assert_eq!(sql[p.start..p.end], r.text[p.formatted_start..p.formatted_start + p.end - p.start]);
        let before = &sql[..p.start];
        assert_eq!(p.line, before.matches('\n').count() + 1);
        assert_eq!(p.column, before.chars().rev().take_while(|c| *c != '\n').count() + 1);
    }
    assert_eq!(r.text.matches("-- [renkov error] ").count(), r.problems.len(), "{}", r.text);
    assert_eq!(format(&r.text, &errors()).text, r.text, "not stable");
    r.text
}

#[test]
fn error_comment_above_the_statement() {
    assert_eq!(
        fmt_errors("select  1;\n-- mine\nselect '한', a\n  from );\nselect x from;\nselect  2"),
        "SELECT\n    1;\n\n-- mine\n-- [renkov error] 7:8 unexpected ')', expected name\nselect '한', a\n  from );\n\n\
         -- [renkov error] 10:14 unexpected ';', expected name\nselect x from;\n\nSELECT\n    2"
    );
    // Without the option there is none.
    assert_eq!(format("select x from;", &plain()).text, "select x from;");
}

#[test]
fn error_comment_is_replaced_and_removed() {
    let old = "-- [renkov error] 9:9 old\n";
    assert_eq!(fmt_errors(&format!("{old}{old}select a from;")), fmt_errors("select a from;"));
    for o in [errors(), plain()] {
        assert_eq!(format(&format!("-- a\n  {old}select a;"), &o).text, "-- a\nSELECT\n    a;");
        // Edits can move it into another statement or behind the last one.
        assert_eq!(format(&format!("select a,\n{old}b\n{old}"), &o).text, "SELECT\n    a,\n    b\n");
        assert_eq!(format(&format!("-- renkov: ignore\n{old}select  from;"), &o).text, "-- renkov: ignore\nselect  from;");
        // Not in text that must not change, and not what only looks like it.
        for sql in [
            format!("-- renkov: ignore-start\n{old}select  from;\n-- renkov: ignore-end"),
            format!("SELECT\n    '\n{old}';"),
            "SELECT\n    1; -- [renkov error] 1:1 x".to_owned(),
        ] {
            assert_eq!(format(&sql, &o).text, sql);
        }
    }
}

#[test]
fn error_comment_in_unusual_places() {
    // Behind a comment on the same line, which can have several lines itself.
    assert_eq!(
        fmt_errors("select 1;\n/* a\n b */ /* c */ select from;"),
        "SELECT\n    1;\n\n-- [renkov error] 6:22 unexpected 'from', expected expression\n/* a\n b */ /* c */ select from;"
    );
    for sql in ["select 'a", "select a from '\n\n';", "select a /* b", "select a b ${c\n};", "-- x\n\nselect from", "select\n\n\n  from"] {
        let out = fmt_errors(sql);
        assert_eq!(out.matches('\n').count(), sql.matches('\n').count() + 1, "{out}");
        assert!(!out.lines().find(|l| l.contains("[renkov error]")).unwrap().contains(['{', '}']), "{out}");
    }
    // The end is behind the last word, because white space there is removed.
    for end in ["", "  ", "\n", "\n\n\n  "] {
        let out = format(&format!("select a\nfrom{end}"), &errors()).text;
        assert_eq!(out.trim_end(), "-- [renkov error] 3:5 unexpected end, expected name\nselect a\nfrom");
        assert_eq!(format(&out, &errors()).text, out);
    }
    // Not a word of the next statement.
    let out = format("alter ;table t", &errors()).text;
    assert!(out.starts_with("-- [renkov error] 2:7 unexpected ';', expected name\nalter ;\n"), "{out}");
    assert_eq!(format(&out, &errors()).text, out);
    let out = format("alter/* a  \n", &errors()).text;
    assert_eq!(out, "-- [renkov error] 2:10 unexpected end, expected name\nalter/* a\n");
    // Line breaks stay the same, also if the only one is that of the comment.
    let out = format("-- [renkov error] 1:1 x\r\nselect from", &errors()).text;
    assert_eq!(out, "-- [renkov error] 2:8 unexpected 'from', expected expression\r\nselect from");
    assert_eq!(format(&out, &errors()).text, out);
    // Nothing else than ASCII in other encodings.
    let (out, _) = format_bytes(b"select a from '\xc7\xd1';", None, &errors());
    assert!(out.starts_with(b"-- [renkov error] 2:15 unexpected ''??'', expected name\n"), "{}", String::from_utf8_lossy(&out));
    // Commands are no errors, and comments do not belong in templates.
    for sql in ["@set x = 1", "{% macro a() %}\nfrom\n{% endmacro %}", "select from {{ a }}"] {
        assert_eq!(format(sql, &errors()).text, sql);
    }
}

#[test]
fn error_comment_in_a_range() {
    let old = "-- [renkov error] 1:1 x\n";
    let sql = format!("{old}select  from;\n  {old}  select from;\n{old}select  from;");
    let at = |s: &str| sql.match_indices(s).map(|(i, _)| i).collect::<Vec<_>>();
    let expected = format!("{old}select  from;\n-- [renkov error] 4:10 unexpected 'from', expected expression\n  select from;\n{old}select  from;");
    // On the statement, or on the comment only.
    for start in [at("select from")[0], at(old)[1]] {
        let r = format_range(&sql, Some(start..start + 3), &errors());
        assert_eq!(r.text, expected);
        assert_eq!((r.problems[0].line, r.problems[0].column), (4, 10));
        assert_eq!(r.problems[0].start, at("from;")[1]);
    }
    let r = format_range("select  1; select from;", Some(12..13), &errors());
    assert_eq!(r.text, "select  1;\n-- [renkov error] 3:9 unexpected 'from', expected expression\n select from;");
    let empty = sql.len()..sql.len();
    assert_eq!(format_range(&sql, Some(empty), &errors()).text, sql);
}
