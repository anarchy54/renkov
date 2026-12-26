"""Collects SQL candidates from a checkout of trinodb/trino.

usage: python3 extract.py path/to/trino > candidates.nul
"""
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
found = []
for f in root.glob("**/*.sql"):
    found.append(f.read_text())
for f in root.glob("docs/**/*.md"):
    for block in re.findall(r"```(?:sql|text)?\n(.*?)```", f.read_text(), re.S):
        found.append(block)
        found += block.split(";")

ESC = {"n": "\n", "t": "\t", "r": "\r", '"': '"', "'": "'", "\\": "\\", "s": " ", "0": "0"}


def unescape(s):
    s = re.sub(r"\\u([0-9a-fA-F]{4})", lambda m: chr(int(m[1], 16)), s)
    return re.sub(r"\\(.)", lambda m: ESC.get(m[1], m[1]), s)


for f in root.glob("core/trino-parser/src/test/java/**/*.java"):
    src = f.read_text()
    for m in re.finditer(r'"""\n(.*?)"""', src, re.S):
        found.append(unescape(m[1]))
    src = re.sub(r'"""\n.*?"""', "x", src, flags=re.S)
    # Concatenated literals.
    for m in re.finditer(r'"(?:[^"\\\n]|\\.)*"(?:\s*\+\s*"(?:[^"\\\n]|\\.)*")*', src):
        found.append("".join(unescape(x) for x in re.findall(r'"((?:[^"\\\n]|\\.)*)"', m[0])))
found = [s.encode("utf-16", "surrogatepass").decode("utf-16", "replace") for s in found]
seen = dict.fromkeys(s for s in found if s.strip() and "\0" not in s)
sys.stdout.write("\0".join(seen))
