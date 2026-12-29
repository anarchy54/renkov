SELECT
    CASE
        WHEN
            status = 'paid'
            AND amount > 10000
            AND created_at >= DATE '2026-01-01'
            AND region = 'KR'
        THEN
            'vip'
        WHEN a AND b THEN 1
        WHEN a <> 1 OR (b AND c) THEN 2
        WHEN regexp_like(
            phone_number_of_the_customer,
            '^(02|0[3-6][1-5])-[0-9]{3,4}-[0-9]{4}(-[0-9]{1,4})?$'
        ) THEN
            1
        ELSE 'normal'
    END AS x
FROM
    t
    JOIN u
        ON (t.a = u.a AND t.b = u.b)
        OR t.c = u.c
WHERE
    a = 1
    OR (b = 2 AND c = 3)
    OR (
        NOT d
        AND e
        AND region = 'KR'
        AND last_login_at >= DATE '2026-01-01'
        AND last_purchase_at >= DATE '2026-01-01'
    );

VALUES
    -- renkov: wrap fill
    ('value'), ('value'), ('value'), ('value'), ('value'), ('value'), ('value'),
    ('value'), ('value'), ('value');

SELECT
    coalesce(
        -- renkov: wrap 2
        a, b,
        c, d
    )
FROM
    t;
