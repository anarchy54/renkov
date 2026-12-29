-- header

WITH
    a AS (
        SELECT
            id,
            name AS n,
            count(*) FILTER (WHERE x > 1) AS cnt,
            sum(
                CASE
                    WHEN a = 1 AND b = 2 THEN 1
                    WHEN b IS NULL THEN 0
                    ELSE -1
                END
            ) OVER (
                PARTITION BY id
                ORDER BY ts DESC
                ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW
            ) AS s
        FROM
            cat.sch.tbl AS t
            LEFT JOIN other AS o
                ON t.id = o.id
                AND o.dt = DATE '2024-01-01'
        WHERE
            1 = 1
            AND (x = 1 OR y IN (1, 2, 3))
            AND z BETWEEN 1 AND 10 -- trailing
        GROUP BY 1, 2
        HAVING
            count(*) > 1
    ),
    b AS (
        SELECT
            max(x)
        FROM
            t
        WHERE
            id IN (
                SELECT
                    id
                FROM
                    q
                WHERE
                    v = 1
            )
    )
SELECT DISTINCT
    a.*,
    b.x AS "한글 별칭", -- the b column
    -- a.foo,
    coalesce(a.name, 'none') || '-' || cast(b.id AS VARCHAR(20)),
    transform(arr, x -> x + 1),
    ARRAY[1, 2, 3][1],
    m['k'],
    json_value(j, 'lax $.a' RETURNING VARCHAR NULL ON EMPTY)
    -- , c.zzz
FROM
    a,
    b
    CROSS JOIN UNNEST(arr, arr2) WITH ORDINALITY AS u (e, f, o)
WHERE
    a.id = b.id
ORDER BY 1 DESC NULLS LAST
LIMIT 10;

INSERT INTO t (a, b)
VALUES
    (1, 'x'),
    (2, 'y');

CREATE TABLE IF NOT EXISTS hive.db.t (
    id BIGINT NOT NULL COMMENT 'pk',
    r ROW(a INTEGER, b VARCHAR(10)),
    m MAP(VARCHAR, ARRAY(DOUBLE)),
    ts TIMESTAMP(6) WITH TIME ZONE
)
COMMENT 'tbl'
WITH (
    format = 'PARQUET',
    partitioning = ARRAY['day(ts)']
);

MERGE INTO t AS a
USING s AS b ON a.id = b.id
WHEN MATCHED AND b.del THEN
    DELETE
WHEN MATCHED THEN
    UPDATE SET
        x = b.x,
        y = b.y
WHEN NOT MATCHED THEN
    INSERT (id, x)
    VALUES
        (b.id, b.x);

WITH
    FUNCTION f(x INTEGER)
        RETURNS INTEGER
        RETURN x * 2,
    FUNCTION g(n BIGINT)
        RETURNS BIGINT
        BEGIN
            DECLARE a, b BIGINT DEFAULT 1;
            IF n <= 2 THEN
                RETURN 1;
            ELSEIF n = 3 THEN
                SET a = 1;
            END IF;
            WHILE n > 2 DO
                SET n = n - 1;
            END WHILE;
            RETURN a;
        END
SELECT
    f(1),
    g(2);

UPDATE t
SET
    a = 1
WHERE
    b = 2;

DELETE FROM t
WHERE
    a = 1
    AND b = 2;

CREATE FUNCTION p(x INTEGER)
    RETURNS INTEGER
    LANGUAGE python
    WITH (
        handler = 'h'
    )
    AS $$
def h(x):
    return x
$$;

SELECT
    *
FROM
    t MATCH_RECOGNIZE (
        PARTITION BY c
        ORDER BY d
        MEASURES
            a.p AS sp,
            last(down.p) AS bp
        ONE ROW PER MATCH
        AFTER MATCH SKIP PAST LAST ROW
        PATTERN (strt down+ up+)
        DEFINE
            down AS down.p < prev(down.p),
            up AS up.p > prev(up.p)
    );
