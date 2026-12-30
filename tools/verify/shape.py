"""Checks how formatted scripts look, which the syntax tree does not show.

usage: python3 shape.py BEFORE AFTER LOG [plain]   (LOG: from batch; plain: default options, no comments)
"""
import collections
import re
import sys

from mutate import TOKEN

TAG = re.compile(r"\{%[-+]?\s*(\w+).*?%\}", re.S)


WIDTH = 80
INDENT = 4


def plain_problems(sql):
    """The same as `problems`, for what depends on the options."""
    if "$$" in sql:
        return
    level = 0
    for i, line in enumerate(sql.split("\n")):
        if not line.strip():
            yield "an empty line in a statement", i
            continue
        indent = len(line) - len(line.lstrip())
        if indent % INDENT or indent > level + INDENT:
            yield "a wrong indentation", i
        level = indent
        if len(line) > WIDTH and re.search(r", (?![^(]*\))| AS \w+,?$", line):
            yield "a long line that could be broken", i


def set_off_comments(sql):
    """The comments behind all SQL that have an empty line above them."""
    out = []
    lines = 0
    for t in TOKEN.findall(sql):
        if t.isspace():
            lines += t.count("\n")
        elif t.startswith(("--", "/*")):
            if lines > 1:
                out.append(t.strip())
            lines = t.endswith("\n")
        else:
            out = []
            lines = 0
    return out


def indented_comments(sql):
    """The comments below all SQL that are indented deeper than it, down to one that is not."""
    out = []
    space = ""
    first = None
    done = False
    for t in TOKEN.findall(sql):
        if t.isspace():
            space += t
            continue
        lines = space.rpartition("\n")
        if first is None and not t.startswith(("--", "/*")):
            first = len(lines[2])
        if not t.startswith(("--", "/*")):
            out = []
            done = False
        elif lines[1] and not done:
            if len(lines[2]) > (first or 0):
                out.append(t.strip())
            else:
                done = True
        # A `--` comment can include its line break.
        space = "\n" if t.endswith("\n") else ""
    return out


def problems(sql):
    """Names the rules that `sql` breaks, with the number of the line."""
    starts = []  # (offset, indentation) of the lines
    at = 0
    for line in sql.split("\n"):
        starts.append((at, len(line) - len(line.lstrip(" \t"))))
        at += len(line) + 1
    # Lines within a comment, text or template are not the formatter's.
    inside = set()
    tokens = []
    at = 0
    line = 0
    for t in TOKEN.findall(sql):
        first = line
        breaks = t.count("\n")
        if not t.isspace():
            tokens.append((t, at, first))
            if not t.startswith("--"):
                inside.update(range(first + 1, first + breaks + 1))
        line += breaks
        at += len(t)

    lines = sql.split("\n")
    for i, text in enumerate(lines):
        if i in inside:
            continue
        if text != text.rstrip() and i + 1 not in inside:
            yield "white space at the end of a line", i
        # A comma cannot move across a tag.
        above = i - 1
        while above > 0 and lines[above].lstrip().startswith(("--", "/*")):
            above -= 1
        if text.strip() == "," and not TAG.search(lines[above]):
            yield "a comma alone on its line", i
    brackets = []
    for t, at, i in tokens:
        start, indent = starts[i]
        if t in ("(", "["):
            brackets.append((t, i))
        elif t in (")", "]") and brackets:
            opened = brackets.pop()[1]
            if TAG.match(lines[opened].lstrip()):
                continue  # the line starts where the tag has to be
            if at == start + indent and i not in inside and opened not in inside and indent != starts[opened][1]:
                yield "a closing bracket that does not line up", i
    tags = []
    for m in TAG.finditer(sql):
        i = sql.count("\n", 0, m.start())
        start, indent = starts[i]
        name = m[1]
        closes = name.startswith("end")
        if (closes or name in ("else", "elif")) and tags:
            opened, statement = tags[-1]
            if m.start() == start + indent and indent != (0 if statement else opened):
                yield "a closing tag that does not line up", i
            if closes:
                tags.pop()
        elif not closes:
            # Behind a semicolon the tag belongs to the next statement, at the margin.
            tags.append((indent, ";" in sql[start:m.start()]))


if __name__ == "__main__":
    before, after = (open(name).read().split("\0") for name in sys.argv[1:3])
    refused = set(re.findall(r"^REFUSED [^\n]*\n(.*?)\n\n(?=REFUSED |UNSTABLE\n|\d+ scripts, )", open(sys.argv[3]).read(), re.S | re.M))
    plain = sys.argv[4:] == ["plain"]
    count = collections.Counter()
    for old, new in zip(before, after, strict=True):
        if old in refused:
            continue
        found = list(problems(new)) + (list(plain_problems(new)) if plain else [])
        if set_off_comments(old) != set_off_comments(new):
            found.append(("an empty line lost above the last comments", new.count("\n")))
        # Comments from inside of the last line can join them. Those behind a template tag around
        # several statements belong to the tag.
        if "{%" not in old and not set(indented_comments(old)) <= set(indented_comments(new)):
            found.append(("indentation lost of the last comments", new.count("\n")))
        for rule, line in found:
            count[rule] += 1
            if count[rule] <= 3:
                print(f"{rule.upper()}, line {line + 1}\n{new}\n")
    for rule, n in count.items():
        print(f"{n} times {rule}")
    print(f"{len(after)} looked at, {sum(count.values())} problems of shape")
    sys.exit(bool(count))
