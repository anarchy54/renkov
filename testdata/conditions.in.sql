select case when status = 'paid' and amount > 10000 and created_at >= date '2026-01-01' and region = 'KR' then 'vip' when a and b then 1 when a != 1 or b and c then 2 when regexp_like(phone_number_of_the_customer, '^(02|0[3-6][1-5])-[0-9]{3,4}-[0-9]{4}(-[0-9]{1,4})?$') then 1 else 'normal' end x from t join u on t.a = u.a and t.b = u.b or t.c = u.c where a = 1 or b = 2 and c = 3 or not d and e and region = 'KR' and last_login_at >= date '2026-01-01' and last_purchase_at >= date '2026-01-01';
values
-- renkov: wrap fill
('value'),('value'),('value'),('value'),('value'),('value'),('value'),('value'),('value'),('value');
select coalesce(
-- renkov: wrap 2
a, b, c, d) from t;
