"""Puts comments and line breaks at random places between tokens.

usage: python3 mutate.py valid.nul SEED > mutated.nul
"""
import random
import re
import sys

TOKEN = re.compile(
    r"--[^\n]*\n?|/\*.*?\*/|\$\$.*?\$\$|(?:[UuXx]&?)?'(?:[^']|'')*'|\"(?:[^\"]|\"\")*\"|`(?:[^`]|``)*`"
    r"|(?:\d[\d_]*\.?\d*|\.\d+)(?:[eE][+-]?\d+)?\w*|\w+|<>|!=|<=|>=|\|\||->|=>|::|\{-|-\}|\s+|.",
    re.S,
)


def mutate(scripts, rnd):
    out = []
    for i, sql in enumerate(scripts):
        n = 0
        parts = []
        rate = rnd.choice([0.03, 0.1, 0.3])
        for t in TOKEN.findall(sql):
            if t.isspace():
                t = rnd.choice([" ", "\n", "\n   ", "\n\n", "  "]) if rnd.random() < 0.5 else t
            elif not t.startswith("--"):
                parts.append(t)
                if rnd.random() < rate and "." not in t:
                    n += 1
                    parts.append(rnd.choice([
                        f" -- c{n}\n", f"\n-- c{n}\n", f"\n      -- c{n}\n", f"\n\n    -- c{n}\n", f" /* c{n} */ ", f"\n/* c{n}\n x */\n", f"\n\n-- c{n}\n\n",
                    ]))
                continue
            parts.append(t)
        out.append("".join(parts))
    return out


if __name__ == "__main__":
    scripts = open(sys.argv[1]).read().split("\0")
    sys.stdout.write("\0".join(mutate(scripts, random.Random(int(sys.argv[2])))))
