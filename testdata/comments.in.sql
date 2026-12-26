select a -- 고객 아이디
     , b -- 이름
--     , c
     , d
from t a -- 메인
left join u -- 서브
  on a.id = u.id -- 키
 -- and a.x = u.x
 and a.y = u.y
where 1=1
--  and a.dt = '20240101'
  and a.dt = '20240102' /* 날짜 */
  -- and b = 1
group by a -- g
  -- , b
order by 1
;

/* 블록
   주석 */
select 1;select 2;
-- 끝
