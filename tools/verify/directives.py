"""Puts `-- renkov:` comments between the lines of formatted scripts and makes other lines untidy.

usage: python3 directives.py SEED < formatted.nul > out.nul
"""
import random
import sys

rnd = random.Random(int(sys.argv[1]))
out = []
for sql in sys.stdin.read().split("\0"):
    lines = sql.split("\n")
    if len(lines) < 5:
        continue
    for _ in range(rnd.choice([1, 1, 2, 3])):
        i = rnd.randrange(len(lines))
        own = len(lines[i]) - len(lines[i].lstrip())
        indent = " " * rnd.choice([0, 4, 8, own])
        kind = rnd.random()
        if kind < 0.4:
            lines.insert(i, indent + "-- renkov: ignore")
        elif kind < 0.7:
            lines.insert(i, indent + "-- renkov: wrap " + rnd.choice(["1", "2", "fill", "keep"]))
        else:
            end = rnd.randrange(i, len(lines))
            if rnd.random() < 0.8:
                lines.insert(i, indent + "-- renkov: ignore-start")
                lines.insert(end + 1, indent + "-- renkov: ignore-end")
            elif "--" not in lines[end]:
                lines[i] = "/* renkov: ignore-start */ " + lines[i]
                lines[end] += " /* renkov: ignore-end */"
    for i, line in enumerate(lines):
        if "--" not in line and "'" not in line and rnd.random() < 0.3:
            lines[i] = line.replace(" = ", "=").replace(", ", " , ")
    out.append("\n".join(lines))
sys.stdout.write("\0".join(out))
