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
            PARTITION BY user_id ORDER BY created_at ASC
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
        WHEN
            a.very_long_column_name = 'some value'
                AND b.another_long_column_name IN ('x', 'y', 'z')
            OR c.flag IS TRUE
        THEN
            'first'
        WHEN x THEN
            (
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
WINDOW
    w AS (PARTITION BY a);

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

GRANT SELECT, INSERT, UPDATE, DELETE
    ON some_catalog.some_schema.some_table_name
    TO USER some_user_name
    WITH GRANT OPTION;

GRANT SELECT ON t TO USER u;

REVOKE GRANT OPTION FOR SELECT, INSERT
    ON some_catalog.some_schema.some_table_name_long
    FROM ROLE some_user_name_x
    GRANTED BY CURRENT_USER;

SELECT
    a /* p */,
    b /* q */
FROM
    t /* x */
WHERE
    a = 1 /* y */
    AND b = 2 /* z */;

SELECT
    a
FROM
    t
WHERE
    status IN (
        'paid',
        'shipped',
        'delivered',
        'returned',
        'cancelled',
        'refunded'
    )
    AND x NOT IN (1, 2)
    AND y IN (
        SELECT
            1
    );

UPDATE t
SET
    a = 1
WHERE
    b = 2;

MERGE INTO t
USING s ON t.id = s.id
WHEN MATCHED THEN
    UPDATE SET
        a = s.a;

WITH SESSION
    a = 1
SELECT
    a
FROM
    t
WINDOW
    w AS (PARTITION BY a);

SELECT
    *
FROM
    t1
    JOIN t2
        ON t1.customer_full_name_long_long
            = t2.customer_full_name_long_long_long_
    JOIN t3 ON t1.a = t3.a
    JOIN t4
        ON t1.customer_full_name_long_long_long_long
            = t4.customer_full_name_long_long_long_long_long;

SELECT
    *
FROM
    t
    JOIN (
        SELECT
            1
    ) AS u
        ON t.a IN (
            SELECT
                1
        );

CREATE FUNCTION f(x INTEGER)
    RETURNS INTEGER
    BEGIN
        CASE x
            WHEN 1 THEN
                RETURN 1;
            ELSE
                RETURN 2;
        END CASE;
    END;

SELECT
    *
FROM
    some_catalog.some_long_schema_name.some_really_long_table_name_for_testing
        AS a_long_alias_name
    JOIN UNNEST(ARRAY[1]) WITH ORDINALITY AS u (a, b) ON TRUE;

SELECT
    sum(col) FILTER (
        WHERE upper(col) = 'VALUE and other long text to overflow'
    ) AS newcol,
    row_number() OVER (
        PARTITION BY customer_id, some_other_column ORDER BY created_at DESC
    ) AS newest_order_rank,
    sum(amount) FILTER (WHERE status = 'paid') OVER (
        PARTITION BY customer_id ORDER BY created_at DESC
    ) AS running_paid,
    sum(amount) FILTER (
        WHERE
            status = 'paid'
            AND refunded_at IS NULL
            AND shipping_region_code = 'KR'
    ) OVER (PARTITION BY customer_id ORDER BY created_at DESC) AS running_paid,
    sum(o.price) OVER (
        PARTITION BY o.customer_id, o.region_code
        ORDER BY o.created_at
        ROWS BETWEEN 6 PRECEDING AND CURRENT ROW
    ) AS moving_amount,
    sum(o.price) OVER (
        PARTITION BY o.customer_identifier, o.shipping_region_code
        ORDER BY o.created_at_timestamp DESC
    ) AS moving_amount,
    listagg(product_name, ', ') WITHIN GROUP (
        ORDER BY product_name ASC NULLS LAST
    ) AS all_the_products,
    sum(price) OVER (PARTITION BY customer_id)
        / nullif(count(*) OVER (PARTITION BY region_code), 0) AS avg_price_xx,
    100.0 * sum(price_in_local_currency)
        / sum(sum(price_in_local_currency)) OVER (
            PARTITION BY region
        ) AS pct_of_total
FROM
    t;

CREATE TABLE t (
    a INTEGER WITH (p = 1),
    b INTEGER
)
WITH (
    format = 'ORC'
);

CREATE TABLE t
WITH (
    format = 'ORC'
)
AS
SELECT
    1;

CREATE SCHEMA s
WITH (
    location = 'x'
);

ANALYZE t
WITH (
    partitions = ARRAY['a']
);

CREATE MATERIALIZED VIEW v
WITH (
    a = 1
)
AS
SELECT
    1;

CREATE CATALOG c USING hive
WITH (
    "a" = 'x'
);

CREATE FUNCTION f()
    RETURNS INTEGER
    LANGUAGE python
    WITH (
        handler = 'x'
    )
    AS $$ x $$;

CREATE BRANCH b
WITH (
    a = 1
) IN TABLE t;

ALTER TABLE t ADD COLUMN a INTEGER WITH (p = 1);
