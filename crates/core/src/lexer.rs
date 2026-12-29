//! Tokenizer. Works on bytes so that it stays fast and never fails: anything it
//! cannot understand becomes an `Op` or `Bad` token and is reported by the parser.
//!
//! Besides Trino's own tokens it understands what people keep in SQL files that a
//! tool expands later: `${var}`, `{{ jinja }}` (part of a word) and
//! `{% jinja %}`, `{# jinja #}` (treated like comments).

use crate::keywords::*;

/// Keywords that usually start a line.
const CLAUSE_START: &[Kw] = &[
    FROM, WHERE, GROUP, HAVING, ORDER, LIMIT, OFFSET, FETCH, WINDOW, UNION, INTERSECT, EXCEPT, AND, OR, SELECT, JOIN,
    INNER, FULL, CROSS, NATURAL, ON, WHEN, ELSE, END, SET, VALUES,
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Word,
    /// `"x"` or `` `x` ``
    Quoted,
    Number,
    /// `'x'`, `U&'x'`
    Str,
    /// `X'00'`
    Binary,
    /// `$$ body $$`
    Dollar,
    Op,
    /// Unterminated string or comment; always reaches the end of the input.
    Bad,
    Eof,
}

#[derive(Clone, Copy, Debug)]
pub struct Token {
    pub kind: Kind,
    pub kw: Kw,
    pub start: u32,
    pub end: u32,
    /// Line breaks between the previous token and this one, comments included.
    pub newlines: u32,
    /// Column (in bytes) where the token starts.
    pub col: u32,
    /// Index of the matching bracket, or 0.
    pub pair: u32,
    /// Comments in front of the token: `comments[lead.0..lead.1]`.
    pub lead: (u32, u32),
    /// Comments behind the token on the same line.
    pub trail: (u32, u32),
}

#[derive(Clone, Copy, Debug)]
pub struct Comment {
    pub start: u32,
    pub end: u32,
    /// Runs to the end of the line (`--`).
    pub line: bool,
    /// Alone on its line(s).
    pub own: bool,
    pub blank_before: bool,
    pub col: u32,
    /// For `{% if %}` the index of its `{% endif %}`; for that and `{% else %}` the index of
    /// the `{% if %}`, or `NO_TAG`; likewise for other tags. Else the index of the comment
    /// itself.
    pub tag: u32,
}

/// The text has no opening tag for a closing one.
pub const NO_TAG: u32 = u32::MAX;

impl Comment {
    /// Is it a template tag like `{% if x %}`, whose place matters?
    pub fn is_tag(&self, text: &[u8]) -> bool {
        text[self.start as usize..].starts_with(b"{%")
    }
}

/// The name of a template tag: `if` in `{%- if x %}`.
fn tag_name(tag: &[u8]) -> &[u8] {
    let from = 2 + tag[2..].iter().take_while(|b| b.is_ascii_whitespace() || matches!(b, b'-' | b'+')).count();
    let len = tag[from..].iter().take_while(|b| is_word(**b)).count();
    &tag[from..from + len]
}

/// Finds the opening tag for each `{% endif %}` or `{% else %}`.
fn match_tags(s: &[u8], comments: &mut [Comment]) {
    let mut open: Vec<(&[u8], usize)> = Vec::new();
    for i in 0..comments.len() {
        let c = comments[i];
        if !c.is_tag(s) {
            continue;
        }
        let name = tag_name(&s[c.start as usize..c.end as usize]);
        if matches!(name, b"else" | b"elif") {
            let of = open.iter().rfind(|(n, _)| matches!(*n, b"if" | b"for"));
            comments[i].tag = of.map_or(NO_TAG, |(_, k)| *k as u32);
        } else if let Some(name) = name.strip_prefix(b"end") {
            comments[i].tag = NO_TAG;
            if let Some(at) = open.iter().rposition(|(n, _)| *n == name) {
                let k = open[at].1;
                comments[i].tag = k as u32;
                comments[k].tag = i as u32;
                open.truncate(at);
            }
        } else {
            open.push((name, i));
        }
    }
}

pub struct Lexed {
    pub tokens: Vec<Token>,
    pub comments: Vec<Comment>,
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80
}

fn find(s: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    let first = needle[0];
    let mut i = from;
    while i + needle.len() <= s.len() {
        if s[i] == first && s[i..].starts_with(needle) {
            return Some(i + needle.len());
        }
        i += 1;
    }
    None
}

/// End of a literal delimited by `q`, where a doubled `q` is an escape.
fn quoted(s: &[u8], mut i: usize, q: u8) -> Option<usize> {
    while i < s.len() {
        if s[i] == q {
            if s.get(i + 1) == Some(&q) {
                i += 2;
                continue;
            }
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

/// End of a `${..}` or `{{..}}` placeholder that starts at `i`.
fn placeholder(s: &[u8], i: usize) -> Option<usize> {
    if s[i..].starts_with(b"${") {
        find(s, i + 2, b"}")
    } else if s[i..].starts_with(b"{{") {
        find(s, i + 2, b"}}")
    } else {
        None
    }
}

fn number_kind(w: &[u8]) -> Kind {
    if !w[0].is_ascii_digit() {
        return Kind::Word;
    }
    let digits = |s: &[u8]| !s.is_empty() && s.iter().all(|b| b.is_ascii_digit() || *b == b'_');
    let radix = w.len() > 2
        && w[0] == b'0'
        && match w[1] | 0x20 {
            b'x' => w[2..].iter().all(|b| b.is_ascii_hexdigit() || *b == b'_'),
            b'o' | b'b' => digits(&w[2..]),
            _ => false,
        };
    if radix || digits(w) {
        return Kind::Number;
    }
    match w.iter().position(|b| b | 0x20 == b'e') {
        Some(e) if digits(&w[..e]) && (e + 1 == w.len() || digits(&w[e + 1..])) => Kind::Number,
        _ => Kind::Word,
    }
}

pub fn lex(s: &[u8]) -> Lexed {
    let mut tokens: Vec<Token> = Vec::with_capacity(s.len() / 5 + 2);
    let mut comments: Vec<Comment> = Vec::new();
    let mut stack: Vec<u32> = Vec::new();
    let mut i = 0;
    let mut line_start = 0;
    let mut newlines = 0u32;
    // Line breaks since the last token or comment.
    let mut gap = 0u32;
    let mut lead_from = 0u32;

    loop {
        // Whitespace.
        while i < s.len() {
            match s[i] {
                b'\n' => {
                    i += 1;
                    newlines += 1;
                    gap += 1;
                    line_start = i;
                }
                b' ' | b'\t' | b'\r' | 0x0b | 0x0c => i += 1,
                // Byte order mark and no-break space, both common in pasted SQL.
                0xef if s[i..].starts_with(b"\xef\xbb\xbf") => i += 3,
                0xc2 if s.get(i + 1) == Some(&0xa0) => i += 2,
                _ => break,
            }
        }
        let start = i;
        let col = (start - line_start) as u32;
        let rest = &s[i..];

        // Comments.
        let comment_end = if rest.starts_with(b"--") {
            let mut e = i;
            while e < s.len() && s[e] != b'\n' {
                e += 1;
            }
            Some((e, true))
        } else if rest.starts_with(b"/*") {
            find(s, i + 2, b"*/").map(|e| (e, false))
        } else if rest.starts_with(b"{%") {
            find(s, i + 2, b"%}").map(|e| (e, false))
        } else if rest.starts_with(b"{#") {
            find(s, i + 2, b"#}").map(|e| (e, false))
        } else {
            None
        };
        if let Some((mut e, line)) = comment_end {
            i = e;
            if line {
                while s[e - 1].is_ascii_whitespace() {
                    e -= 1;
                }
            }
            comments.push(Comment {
                start: start as u32,
                end: e as u32,
                line,
                // Completed below, once it is known what follows.
                own: gap > 0 || tokens.is_empty() && comments.is_empty(),
                blank_before: gap > 1,
                col,
                tag: comments.len() as u32,
            });
            for (k, b) in s[start..e].iter().enumerate() {
                if *b == b'\n' {
                    newlines += 1;
                    line_start = start + k + 1;
                }
            }
            gap = 0;
            continue;
        }

        // Everything else is a token.
        let (kind, end) = match rest.first() {
            None => (Kind::Eof, i),
            Some(&b) => match b {
                b'\'' => match quoted(s, i + 1, b'\'') {
                    Some(e) => (Kind::Str, e),
                    None => (Kind::Bad, s.len()),
                },
                b'"' | b'`' => match quoted(s, i + 1, b) {
                    Some(e) => (Kind::Quoted, e),
                    None => (Kind::Bad, s.len()),
                },
                b'x' | b'X' if rest.get(1) == Some(&b'\'') => match find(s, i + 2, b"'") {
                    Some(e) => (Kind::Binary, e),
                    None => (Kind::Bad, s.len()),
                },
                b'u' | b'U' if rest[1..].starts_with(b"&'") => match quoted(s, i + 3, b'\'') {
                    Some(e) => (Kind::Str, e),
                    None => (Kind::Bad, s.len()),
                },
                b'$' if rest.starts_with(b"$$") => match find(s, i + 2, b"$$") {
                    Some(e) => (Kind::Dollar, e),
                    None => (Kind::Bad, s.len()),
                },
                b'/' if rest.starts_with(b"/*") => (Kind::Bad, s.len()),
                b'.' if rest.get(1).is_some_and(u8::is_ascii_digit)
                    && !tokens.last().is_some_and(|t| {
                        t.end as usize == i && matches!(t.kind, Kind::Word | Kind::Quoted)
                    }) =>
                {
                    let mut e = i + 1;
                    while e < s.len() && (s[e].is_ascii_digit() || s[e] == b'_') {
                        e += 1;
                    }
                    (Kind::Number, exponent(s, e))
                }
                _ if is_word(b) || placeholder(s, i).is_some() => {
                    let mut e = i;
                    let mut plain = true;
                    while e < s.len() {
                        if is_word(s[e]) {
                            e += 1;
                        } else if let Some(p) = placeholder(s, e) {
                            e = p;
                            plain = false;
                        } else {
                            break;
                        }
                    }
                    let mut kind = if plain { number_kind(&s[i..e]) } else { Kind::Word };
                    if kind == Kind::Number {
                        let hex = s[i..e].iter().any(|b| b.is_ascii_alphabetic());
                        if !hex && s.get(e) == Some(&b'.') {
                            e += 1;
                            while e < s.len() && (s[e].is_ascii_digit() || s[e] == b'_') {
                                e += 1;
                            }
                            e = exponent(s, e);
                        } else if s[e - 1] | 0x20 == b'e' && s[i..e - 1].iter().all(u8::is_ascii_digit) {
                            let x = exponent(s, e - 1);
                            if x == e - 1 {
                                kind = Kind::Word;
                            } else {
                                e = x;
                            }
                        }
                    }
                    (kind, e)
                }
                _ => {
                    let two = rest.get(..2).unwrap_or(b"");
                    let n = match two {
                        b"<>" | b"!=" | b"<=" | b">=" | b"||" | b"->" | b"=>" | b"::" | b"{-" | b"-}" => 2,
                        _ => 1,
                    };
                    (Kind::Op, i + n)
                }
            },
        };

        let kw = if kind == Kind::Word { lookup(&s[start..end]) } else { NO_KW };
        // Distribute the comments since the previous token.
        let lead_to = comments.len() as u32;
        let mut split = lead_from;
        if let Some(prev) = tokens.last_mut() {
            let same_line = newlines == 0;
            let sticky = same_line
                && (kind == Kind::Eof || kind == Kind::Op && matches!(s[start], b',' | b')' | b';' | b']'));
            while split < lead_to {
                let c = &comments[split as usize];
                // `/* c */` between an expression and a clause belongs to the expression,
                // because the clause gets its own line. Templates like `{% if x %}` do not.
                let ends = CLAUSE_START.contains(&kw)
                    && (prev.kind != Kind::Op || matches!(s[prev.start as usize], b')' | b']' | b'*'))
                    && s[c.start as usize] == b'/';
                if c.own || same_line && !sticky && !ends {
                    break;
                }
                split += 1;
            }
            prev.trail = (lead_from, split);
        }
        // A comment is on its own line(s) if a line break follows it as well.
        for k in split..lead_to {
            let next_breaks = match comments.get(k as usize + 1) {
                Some(n) => n.own,
                None => gap > 0 || kind == Kind::Eof,
            };
            let c = &mut comments[k as usize];
            c.own = c.line || c.own && next_breaks;
        }

        let index = tokens.len() as u32;
        let mut token = Token {
            kind,
            kw,
            start: start as u32,
            end: end as u32,
            newlines,
            col,
            pair: 0,
            lead: (split, lead_to),
            trail: (0, 0),
        };
        if kind == Kind::Op {
            match s[start] {
                b'(' | b'[' => stack.push(index),
                c @ (b')' | b']') => {
                    let open = if c == b')' { b'(' } else { b'[' };
                    if let Some(&o) = stack.last() {
                        if s[tokens[o as usize].start as usize] == open {
                            stack.pop();
                            tokens[o as usize].pair = index;
                            token.pair = o;
                        }
                    }
                }
                // Brackets never span statements.
                b';' => stack.clear(),
                _ => {}
            }
        }
        tokens.push(token);
        if kind == Kind::Eof {
            match_tags(s, &mut comments);
            return Lexed { tokens, comments };
        }
        for (k, b) in s[start..end].iter().enumerate() {
            if *b == b'\n' {
                line_start = start + k + 1;
            }
        }
        lead_from = lead_to;
        newlines = 0;
        gap = 0;
        i = end;
    }
}

fn exponent(s: &[u8], e: usize) -> usize {
    if s.get(e).is_some_and(|b| b | 0x20 == b'e') {
        let mut k = e + 1;
        if matches!(s.get(k), Some(b'+' | b'-')) {
            k += 1;
        }
        let digits = k;
        while k < s.len() && s[k].is_ascii_digit() {
            k += 1;
        }
        if k > digits {
            return k;
        }
    }
    e
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(s: &str) -> Vec<&str> {
        let l = lex(s.as_bytes());
        l.tokens[..l.tokens.len() - 1].iter().map(|t| &s[t.start as usize..t.end as usize]).collect()
    }

    #[test]
    fn numbers() {
        assert_eq!(texts("1e10 1.5E-3 .5 1. 0xFF 1_000 1e+5 1a"), ["1e10", "1.5E-3", ".5", "1.", "0xFF", "1_000", "1e+5", "1a"]);
    }

    #[test]
    fn literals_and_templates() {
        assert_eq!(texts("'a''b' U&'x' X'00' $$ a;b $$"), ["'a''b'", "U&'x'", "X'00'", "$$ a;b $$"]);
        assert_eq!(texts("t_${d}.x {{ ref('a') }}"), ["t_${d}", ".", "x", "{{ ref('a') }}"]);
    }

    #[test]
    fn comment_attachment() {
        let l = lex(b"a, -- one\n-- two\nb /* c */ , d");
        assert_eq!(l.tokens[1].trail, (0, 1));
        assert_eq!(l.tokens[2].lead, (1, 2));
        assert_eq!(l.tokens[2].trail, (2, 3));
        assert!(l.comments[1].own);
    }
}
