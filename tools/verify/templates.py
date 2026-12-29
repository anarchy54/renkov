"""Scripts with template tags.

usage: python3 templates.py branches SEED > out.nul   optional parts and alternatives
       python3 templates.py anywhere SEED > out.nul   tags at random places
       python3 templates.py render true|false < in.nul > out.nul   what a template stands for
"""
import random
import re
import sys

BRANCHES = [
    "select a[, b] from t",
    "select a,[b,] c from t",
    "select a[x] from t",
    "select[a|b] from t",
    "select f(a[, b]) from t",
    "select case when a = 1 then 1[when a = 2 then 2] else 3 end from t",
    "select a from[t|u] where a = 1",
    "select a from t[join u on t.a = u.a] where a = 1",
    "select a from t join u on t.a = u.a[and t.b = u.b] where a = 1",
    "select a from t[where a = 1] limit 5",
    "select a from t where[a = 1|b = 2]",
    "select a from t where a =[1|2]",
    "select a from t where a = 1[and b = 2] and c = 3",
    "select a from t where a = 1[and a = 1|and b = 2]",
    "select a from t where a in (1[, 2])",
    "select a from t group by 1[, 2] order by 1",
    "select a from t order by a[desc|asc]",
    "select 1 from t[limit 10]",
    "select 1[union all select 2]",
    "with a as (select 1)[, b as (select 2)] select * from a",
    "with[b as (select 2),] a as (select 1) select * from a",
    "create table t (a int[, b int])",
    "insert into t values (1)[, (2)]",
    "update t set a = 1[, b = 2] where c = 1",
]
ANYWHERE = [
    "select a , f ( b , c ) , d from t join u on t . x = u . x where a = 1 and b in ( 1 , 2 ) group by 1 , 2 "
    "having x > 1 order by 1 , 2 limit 5",
    "with a as ( select 1 , 2 ) , b as ( select 3 ) select case when a then b when c then d else e end , x from a "
    "union all select 1 , 2 from b where exists ( select 1 from c ) or a = 1",
    "insert into t select a , b from ( select 1 , 2 from x where y = 1 ) as q where a = 1",
    "create table t ( a int , b varchar ( 10 ) , c int ) with ( format = 1 , x = 2 )",
    "update t set a = 1 , b = 2 where c = 1 and d = 2",
    "merge into t using s on t . a = s . a and t . b = s . b when matched then update set a = 1 , b = 2 "
    "when not matched then insert ( a , b ) values ( 1 , 2 )",
    "select 1 ; select a , b from t ; select 2",
]


def branches(rnd):
    space = lambda: rnd.choice([" ", " ", "\n", "\n", "\n  "])

    def tags(m):
        parts = ["{% if x %}", m[1]] + (["{% else %}", m[2]] if m[2] else []) + ["{% endif %}"]
        return space() + "".join(p + space() for p in parts)

    return [re.sub(r"\[([^]|]*)(?:\|([^]]*))?\]", tags, sql) for sql in BRANCHES for _ in range(60)]


def anywhere(rnd):
    out = []
    for _ in range(6000):
        words = rnd.choice(ANYWHERE).split(" ")
        tags = [[] for _ in range(len(words) + 1)]
        pairs = []
        for _ in range(rnd.randint(1, 3)):
            a, b = sorted(rnd.sample(range(len(words) + 1), 2))
            crossed = any(x < a < y < b or a < x < b < y for x, y in pairs)
            if crossed or tags[a] or tags[b] or ";" in words[a:b]:
                continue
            pairs.append((a, b))
            name = rnd.choice(["if", "for"])
            tags[a].append("{% " + name + " x %}")
            tags[b].append("{% end" + name + " %}")
            if len(pairs) == 1 and b - a > 2 and rnd.random() < 0.3:
                tags[rnd.randint(a + 1, b - 1)].append("{% else %}")
        sql = ""
        for i, here in enumerate(tags):
            for tag in here:
                sql += ("\n" + " " * rnd.choice([0, 0, 4, 8]) if rnd.random() < 0.85 else " ") + tag
                if rnd.random() < 0.1:
                    sql += "\n" + " " * rnd.choice([0, 4]) + rnd.choice(["-- c", "/* c */"])
            if i < len(words):
                own = sql.endswith("-- c") or rnd.random() < (0.85 if here else 0.1)
                sql += ("\n" + " " * rnd.choice([0, 0, 4]) if own else " ") + words[i]
        out.append(sql)
    return out


def render(sql, value):
    pattern = r"\{% if x %\}(.*?)(?:\{% else %\}(.*?))?\{% endif %\}"
    return re.sub(pattern, lambda m: m[1] if value else m[2] or "", sql, flags=re.S)


if sys.argv[1] == "render":
    result = [render(sql, sys.argv[2] == "true") for sql in sys.stdin.read().split("\0")]
else:
    result = {"branches": branches, "anywhere": anywhere}[sys.argv[1]](random.Random(int(sys.argv[2])))
sys.stdout.write("\0".join(result))
