{{ config(materialized='table') }}
select {{ dbt_utils.star(ref('x')) }}, a from {{ ref('orders') }} o where dt >= '${start}' and id = :id and x_${suffix}.y > {{ var('n') }} {% if is_incremental() %} and ts > (select max(ts) from {{ this }}) {% endif %} limit :lim
;
@set x = 1
select user_id, date_diff('day', first_value(created_at) over (partition by user_id order by created_at asc), last_value(created_at) over (partition by user_id order by created_at asc rows between unbounded preceding and unbounded following)) as active_days, round(sum(case when status = 'PAID' then amount * (1 - discount_rate) else 0 end) * 100.0 / nullif(sum(amount), 0), 2) as paid_ratio, sum(a)/sum(b) r,
case when a.very_long_column_name = 'some value' and b.another_long_column_name in ('x','y','z') or c.flag is true then 'first' when x then (case when y then 1 else 2 end) else null end label
from hive.sales.fact_orders as fo inner join (select id, max(dt) dt from dim where valid group by id) d on fo.id = d.id left join lateral (select 1) l on true
where fo.dt between date_add('day', -7, current_date) and current_date and exists (select 1 from blacklist b where b.id = fo.id) and not (fo.a = 1 or fo.b = 2 and fo.c = 3) and (fo.region_name = 'KR-SEOUL-GANGNAM' or fo.region_name = 'KR-SEOUL-SEOCHO' or fo.region_name = 'KR-BUSAN') and (a, b) in (select a, b from z union all select c, d from y)
group by grouping sets ((user_id), (user_id, status), ()), rollup(a, b) order by paid_ratio desc, user_id offset 5 rows fetch first 10 rows only;
select id from t where id in (100001,100002,100003,100004,100005,100006,100007,100008,100009,100010,100011,100012,100013,100014,100015,100016) and url like '%aaa%' escape '\' ;
select json_object('a' : 1, 'b' : x null on null), cast(row(1,'a') as row(x bigint, y varchar)), ts at time zone 'Asia/Seoul', interval '1' day, - -1, a||b||c, json_query(payload, 'strict $.items[*].name' returning varchar with conditional array wrapper keep quotes empty array on empty error on error) j,
listagg(name, ',' on overflow truncate '...' with count) within group (order by name) filter (where name <> ''), map_filter(m, (k, v) -> v > 10 and k <> 'x'), reduce(arr, cast(row(0.0, 0) as row(sum double, count integer)), (s, x) -> cast(row(x + s.sum, s.count + 1) as row(sum double, count integer)), s -> if(s.count = 0, null, s.sum / s.count));
SELECT * FROM json_table('[{"a":1}]', 'lax $[*]' columns (id for ordinality, a integer path 'lax $.a' default 0 on empty, nested path 'lax $.b[*]' columns (c varchar(10) path 'lax $'))) as jt;
select * from table(exclude_columns(input => table(orders), columns => descriptor(clerk, comment)));
select * from t for version as of 123 tablesample bernoulli (10) window w as (partition by a);
alter table t execute optimize(file_size_threshold => '128MB') where dt = date '2024-01-01';
create or replace view v security invoker as select 1; grant select, insert on table a.b to role analyst with grant option;
explain analyze select 1 union select 2 intersect (select 3 limit 1)
grant select, insert, update, delete on some_catalog.some_schema.some_table_name to user some_user_name with grant option;
grant select on t to user u; revoke grant option for select, insert on some_catalog.some_schema.some_table_name_long from role some_user_name_x granted by current_user;
select a /* p */, b /* q */ from t /* x */ where a=1 /* y */ and b=2 /* z */;
select a from t where status in ('paid', 'shipped', 'delivered', 'returned', 'cancelled', 'refunded') and x not in (1,2) and y in (select 1);
update t set a=1 where b=2;
merge into t using s on t.id=s.id when matched then update set a=s.a;
with session a=1 select a from t window w as (partition by a);
select * from t1 join t2 on t1.customer_full_name_long_long = t2.customer_full_name_long_long_long_ join t3 on t1.a=t3.a join t4 on t1.customer_full_name_long_long_long_long = t4.customer_full_name_long_long_long_long_long;
select * from t join (select 1) u on t.a in (select 1);
create function f(x int) returns int begin case x when 1 then return 1; else return 2; end case; end;
select * from some_catalog.some_long_schema_name.some_really_long_table_name_for_testing as a_long_alias_name join unnest(array[1]) with ordinality u(a,b) on true;
select sum(col) filter (where upper(col) = 'VALUE and other long text to overflow') as newcol,
row_number() over (partition by customer_id, some_other_column order by created_at desc) as newest_order_rank,
sum(amount) filter (where status = 'paid') over (partition by customer_id order by created_at desc) as running_paid,
sum(amount) filter (where status = 'paid' and refunded_at is null and shipping_region_code = 'KR') over (partition by customer_id order by created_at desc) as running_paid,
sum(o.price) over (partition by o.customer_id, o.region_code order by o.created_at rows between 6 preceding and current row) as moving_amount,
sum(o.price) over (partition by o.customer_identifier, o.shipping_region_code order by o.created_at_timestamp desc) as moving_amount,
listagg(product_name, ', ') within group (order by product_name asc nulls last) as all_the_products,
sum(price) over (partition by customer_id) / nullif(count(*) over (partition by region_code), 0) as avg_price_xx,
100.0 * sum(price_in_local_currency) / sum(sum(price_in_local_currency)) over (partition by region) as pct_of_total
from t;
create table t (a int with (p=1), b int) with (format='ORC'); create table t with (format='ORC') as select 1; create schema s with (location='x'); analyze t with (partitions=array['a']); create materialized view v with (a=1) as select 1; create catalog c using hive with ("a"='x'); create function f() returns int language python with (handler='x') as $$ x $$; create branch b with (a=1) in table t; alter table t add column a int with (p=1);
