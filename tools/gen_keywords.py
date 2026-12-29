"""Regenerates crates/core/src/keywords.rs from Trino's SqlBase.g4.

usage: python3 tools/gen_keywords.py path/to/SqlBase.g4 > crates/core/src/keywords.rs
"""
import re
import sys

grammar = open(sys.argv[1]).read()
keywords = set(re.findall(r"^([A-Z_0-9]+) ?: '[A-Z_0-9]+';", grammar, re.M)) | {"SKIP"}
rule = grammar[grammar.index("\nnonReserved"):]
rule = rule[rule.index(": ABSENT"):]
rule = rule[:rule.index("\n    ;")]
non_reserved = set(re.findall(r"[A-Z_0-9]+", rule)) | {"SKIP"}
assert non_reserved <= keywords, non_reserved - keywords
keywords = sorted(keywords)

print("//! Trino keywords. Generated from Trino's `SqlBase.g4` by tools/gen_keywords.py.")
print("//! The grammar is under the Apache License 2.0, see THIRD-PARTY-NOTICES.txt.\n")
print("#![allow(dead_code)]\n")
print("pub type Kw = u16;\n\n/// Not a keyword.\npub const NO_KW: Kw = 0;\n")
for i, k in enumerate(keywords, 1):
    print(f"pub const {k}: Kw = {i};")
print("\n/// (text, reserved), sorted by text because `lookup` uses binary search.")
print(f"pub static KEYWORDS: [(&str, bool); {len(keywords)}] = [")
for k in keywords:
    print(f'    ("{k}", {str(k not in non_reserved).lower()}),')
print("];\n\nconst MAX_LEN: usize = %d;" % max(map(len, keywords)))
print("""
pub fn lookup(word: &[u8]) -> Kw {
    if word.len() < 2 || word.len() > MAX_LEN {
        return NO_KW;
    }
    let mut buf = [0u8; MAX_LEN];
    for (d, s) in buf.iter_mut().zip(word) {
        *d = s.to_ascii_uppercase();
    }
    let key = &buf[..word.len()];
    match KEYWORDS.binary_search_by(|(k, _)| k.as_bytes().cmp(key)) {
        Ok(i) => (i + 1) as Kw,
        Err(_) => NO_KW,
    }
}

pub fn is_reserved(kw: Kw) -> bool {
    kw != NO_KW && KEYWORDS[kw as usize - 1].1
}

pub fn text(kw: Kw) -> &'static str {
    if kw == NO_KW {
        ""
    } else {
        KEYWORDS[kw as usize - 1].0
    }
}""")
