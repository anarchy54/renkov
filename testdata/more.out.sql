{{ config(materialized='table') }}

SELECT
    {{ dbt_utils.star(ref('x')) }},
    a
FROM
    {{ ref('orders') }} AS o
WHERE
    dt >= '${start}'
    AND id = :id
    AND x_${suffix}.y > {{ var('n') }}
    {% if is_incremental() %} AND ts > (
        SELECT
            max(ts)
        FROM
            {{ this }}
    )
{% endif %} LIMIT :lim;

@set x = 1

SELECT
    user_id,
    date_diff(
        'day',
        first_value(created_at) OVER (
            PARTITION BY user_id
            ORDER BY created_at ASC
        ),
        last_value(created_at) OVER (
            PARTITION BY user_id
            ORDER BY created_at ASC
            ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING
        )
    ) AS active_days,
    round(
        sum(
            CASE
                WHEN status = 'PAID' THEN amount * (1 - discount_rate)
                ELSE 0
            END
        ) * 100.0 / nullif(sum(amount), 0),
        2
    ) AS paid_ratio,
    sum(a) / sum(b) AS r,
    CASE
        WHEN a.very_long_column_name = 'some value'
            AND b.another_long_column_name IN ('x', 'y', 'z')
            OR c.flag IS TRUE
            THEN 'first'
        WHEN x THEN (
            CASE
                WHEN y THEN 1
                ELSE 2
            END
        )
        ELSE NULL
    END AS label
FROM
    hive.sales.fact_orders AS fo
    INNER JOIN (
        SELECT
            id,
            max(dt) AS dt
        FROM
            dim
        WHERE
            valid
        GROUP BY id
    ) AS d ON fo.id = d.id
    LEFT JOIN LATERAL (
        SELECT
            1
    ) AS l ON TRUE
WHERE
    fo.dt BETWEEN date_add('day', -7, CURRENT_DATE) AND CURRENT_DATE
    AND EXISTS (
        SELECT
            1
        FROM
            blacklist AS b
        WHERE
            b.id = fo.id
    )
    AND NOT (fo.a = 1 OR fo.b = 2 AND fo.c = 3)
    AND (
        fo.region_name = 'KR-SEOUL-GANGNAM'
        OR fo.region_name = 'KR-SEOUL-SEOCHO'
        OR fo.region_name = 'KR-BUSAN'
    )
    AND (a, b) IN (
        SELECT
            a,
            b
        FROM
            z
        UNION ALL
        SELECT
            c,
            d
        FROM
            y
    )
GROUP BY GROUPING SETS ((user_id), (user_id, status), ()), ROLLUP (a, b)
ORDER BY paid_ratio DESC, user_id
OFFSET 5 ROWS
FETCH FIRST 10 ROWS ONLY;

SELECT
    id
FROM
    t
WHERE
    id IN (
        100001,
        100002,
        100003,
        100004,
        100005,
        100006,
        100007,
        100008,
        100009,
        100010,
        100011,
        100012,
        100013,
        100014,
        100015,
        100016
    )
    AND url LIKE '%aaa%' ESCAPE '\';

SELECT
    json_object('a': 1, 'b': x NULL ON NULL),
    cast(ROW(1, 'a') AS ROW(x BIGINT, y VARCHAR)),
    ts AT TIME ZONE 'Asia/Seoul',
    INTERVAL '1' DAY,
    - -1,
    a || b || c,
    json_query(
        payload,
        'strict $.items[*].name'
        RETURNING VARCHAR
        WITH CONDITIONAL ARRAY WRAPPER
        KEEP QUOTES
        EMPTY ARRAY ON EMPTY
        ERROR ON ERROR
    ) AS j,
    listagg(name, ',' ON OVERFLOW TRUNCATE '...' WITH COUNT) WITHIN GROUP (
        ORDER BY name
    ) FILTER (WHERE name <> ''),
    map_filter(m, (k, v) -> v > 10 AND k <> 'x'),
    reduce(
        arr,
        cast(ROW(0.0, 0) AS ROW(sum DOUBLE, count INTEGER)),
        (s, x) -> cast(
            ROW(x + s.sum, s.count + 1) AS ROW(sum DOUBLE, count INTEGER)
        ),
        s -> if(s.count = 0, NULL, s.sum / s.count)
    );

SELECT
    *
FROM
    JSON_TABLE(
        '[{"a":1}]',
        'lax $[*]'
        COLUMNS (
            id FOR ORDINALITY,
            a INTEGER PATH 'lax $.a' DEFAULT 0 ON EMPTY,
            NESTED PATH 'lax $.b[*]' COLUMNS (
                c VARCHAR(10) PATH 'lax $'
            )
        )
    ) AS jt;

SELECT
    *
FROM
    TABLE(
        exclude_columns(
            input => TABLE(orders),
            columns => DESCRIPTOR(clerk, comment)
        )
    );

SELECT
    *
FROM
    t FOR VERSION AS OF 123 TABLESAMPLE BERNOULLI (10)
WINDOW w AS (PARTITION BY a);

ALTER TABLE t EXECUTE optimize(file_size_threshold => '128MB')
WHERE
    dt = DATE '2024-01-01';

CREATE OR REPLACE VIEW v
SECURITY INVOKER
AS
SELECT
    1;

GRANT SELECT, INSERT ON TABLE a.b TO ROLE analyst WITH GRANT OPTION;

EXPLAIN ANALYZE
SELECT
    1
UNION
SELECT
    2
INTERSECT
(
    SELECT
        3
    LIMIT 1
)
