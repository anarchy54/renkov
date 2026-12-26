-- header

with a as (select id, name n, count(*) filter (where x>1) cnt, sum(case when a=1 and b=2 then 1 when b is null then 0 else -1 end) over (partition by id order by ts desc rows between unbounded preceding and current row) as s from cat.sch.tbl t left join other o on t.id=o.id and o.dt = date '2024-01-01' where 1=1 and (x = 1 or y in (1,2,3)) and z between 1 and 10 -- trailing
 group by 1,2 having count(*)>1
), b as (select max(x) from t where id in (select id from q where v = 1))
select distinct a.*, b.x as "한글 별칭", -- the b column
 -- a.foo,
 coalesce(a.name, 'none') || '-' || cast(b.id as varchar(20)), transform(arr, x -> x + 1), array[1,2,3][1], m['k'], json_value(j, 'lax $.a' returning varchar null on empty)
 -- , c.zzz
from a, b cross join unnest(arr, arr2) with ordinality as u(e, f, o)
where a.id=b.id order by 1 desc nulls last limit 10;
insert into t (a,b) values (1,'x'),(2,'y');
create table if not exists hive.db.t (id bigint not null comment 'pk', r row(a int, b varchar(10)), m map(varchar, array(double)), ts timestamp(6) with time zone) comment 'tbl' with (format='PARQUET', partitioning=array['day(ts)']);
merge into t a using s b on a.id=b.id when matched and b.del then delete when matched then update set x=b.x, y=b.y when not matched then insert (id,x) values (b.id,b.x);
with function f(x int) returns int return x*2, function g(n bigint) returns bigint begin declare a, b bigint default 1; if n<=2 then return 1; elseif n=3 then set a=1; end if; while n > 2 do set n = n-1; end while; return a; end select f(1), g(2);
update t set a=1 where b=2; delete from t where a=1 and b=2; 
create function p(x int) returns int language python with (handler='h') as $$
def h(x):
    return x
$$;
select * from t match_recognize (partition by c order by d measures a.p as sp, last(down.p) as bp one row per match after match skip past last row pattern (strt down+ up+) define down as down.p < prev(down.p), up as up.p > prev(up.p));
