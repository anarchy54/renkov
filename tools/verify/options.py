"""Prints random formatter options, all of which keep the syntax tree as Verify compares it.

usage: python3 options.py SEED
"""
import pathlib
import random
import re
import sys

rnd = random.Random(int(sys.argv[1]))
source = (pathlib.Path(__file__).parent / "../../crates/core/src/lib.rs").read_text()
# From the code, so that new options are tried as well.
flags = re.findall(r'"([a-z-]+)" => self\.\w+ = flag\(\)\?', source)
assert len(flags) > 25, flags
values = {name: ["true", "false"] for name in flags}
values["add-semicolon"] = ["false"]
values["line-width"] = ["20", "40", "60", "80", "80", "120"]
values["indent-width"] = ["1", "2", "4", "8"]
values["keyword-case"] = ["upper", "lower", "preserve"]
values["comma-style"] = ["trailing", "leading"]
values["then-style"] = ["indented", "aligned", "trailing"]
values["on-style"] = ["trailing", "leading"]
print(*(f"{name}={rnd.choice(v)}" for name, v in values.items()))
