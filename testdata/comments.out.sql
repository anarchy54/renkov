SELECT
    a, -- 고객 아이디
    b, -- 이름
    --     , c
    d
FROM
    t AS a -- 메인
    LEFT JOIN u ON -- 서브
        a.id = u.id -- 키
        -- and a.x = u.x
        AND a.y = u.y
WHERE
    1 = 1
    --  and a.dt = '20240101'
    AND a.dt = '20240102' /* 날짜 */
    -- and b = 1
GROUP BY
    a -- g
    -- , b
ORDER BY 1;

/* 블록
   주석 */
SELECT
    1;

SELECT
    2;
-- 끝
