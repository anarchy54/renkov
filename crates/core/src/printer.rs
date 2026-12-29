//! Turns the parser's flat command stream into text.
//!
//! The layout model is the usual one (groups that are printed on one line if they
//! fit and are broken otherwise), but commands live in one flat vector. All widths
//! come from prefix sums, so printing is linear in the number of commands.

use crate::lexer::{Comment, Token, NO_TAG};
use crate::{Case, Options};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Nop,
    /// Token text.
    Tok(u32, Case),
    /// Other text in place of a token.
    Sub(u32, Case, Sub),
    /// The last token of a statement, with a semicolon that is not in the source.
    Last(u32, Case, Sub),
    /// The keyword `AS`, which is not in the source.
    As,
    /// A block comment inside a line.
    Inline(u32),
    /// A comment that is held back until the next line break.
    Trail(u32),
    /// A comment that has its own line.
    Own(u32),
    /// The source text between two byte offsets, without adding indentation.
    Raw(u32, u32),
    Space,
    /// Spaces that align the columns of a list.
    Pad(u32),
    /// Space, or a line break if the group is broken.
    Line,
    /// Nothing, or a line break if the group is broken.
    Soft,
    /// Always a line break; breaks all groups around it.
    Hard,
    /// Line break plus an empty line.
    Blank,
    /// Space, or a line break if all of the item behind it, up to the next `Pack` or the
    /// end of the group, does not fit on the rest of the line.
    Pack,
    /// Start of a group; `end` is the index of its `GroupEnd`.
    Group { end: u32, force: bool },
    /// Like `Group`, but broken only if a line of its own would be too short, for items
    /// whose place is fixed.
    Item { end: u32 },
    GroupEnd,
    /// Like `Pack` for the commands up to `end`, which are indented after a break. If they
    /// end with `OVER (..)` or the like, `tail` is the parenthesis, else 0. An `alias` also
    /// breaks at the end of a broken expression without closing parenthesis, where it would
    /// be hard to see. With `STAYS` as `tail` it breaks only there.
    Wrap { end: u32, tail: u32, alias: bool },
    WrapEnd,
    /// Space, or a line break if the group closed just before was broken or if what is up to
    /// `end` does not fit on the rest of the line. What follows is indented if
    /// `indent` is set. `case` is the same for all branches of a CASE expression, else 0:
    /// if one of them is broken here, all are.
    Follow { end: u32, indent: bool, after: After, case: u32 },
    /// In front of the first operator of `a + b + ..`; `end` is the last one. Its `Wrap`s
    /// are all broken if the rest does not fit.
    Chain { end: u32 },
    Indent,
    Dedent,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum After {
    /// `THEN value` behind the condition. It stays there if that ends with a closing
    /// parenthesis on a line of its own.
    Condition,
    /// The value behind `THEN`.
    Then,
    /// The value behind `ELSE` or `RETURN`, which does not make the branches break.
    Else,
}

/// A branch that is broken makes nested ones narrower, so that one pass can be too few.
const MAX_PASSES: usize = 10;

/// See `Cmd::Wrap`.
pub const STAYS: u32 = u32::MAX;

/// What is written in place of a token: the usual name of a type or operator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sub {
    /// The token itself.
    No,
    /// `INT`
    Integer,
    /// `PRECISION` in `DOUBLE PRECISION`
    Empty,
    /// `<` in `ARRAY<..>`
    Open,
    /// `>` in `ARRAY<..>`
    Close,
    /// `!=`
    NotEqual,
}

impl Sub {
    /// The text for `token`, in the case of its first letter.
    pub fn text(self, token: &[u8]) -> &[u8] {
        match self {
            Sub::No => token,
            Sub::Integer if token[0] == b'i' => b"integer",
            Sub::Integer => b"INTEGER",
            Sub::Empty => b"",
            Sub::Open => b"(",
            Sub::Close => b")",
            Sub::NotEqual => b"<>",
        }
    }
}

/// Width of `cmds` on one line, or `None` if they need several.
pub fn flat_width(cmds: &[Cmd], src: &Source) -> Option<u32> {
    let mut w = 0;
    for c in cmds {
        w += match *c {
            Cmd::Tok(k, _) => {
                let t = &src.tokens[k as usize];
                text_width(&src.text[t.start as usize..t.end as usize])
            }
            Cmd::Sub(k, _, sub) => src.sub(k, sub).len() as u32,
            Cmd::Last(k, _, sub) => text_width(src.sub(k, sub)) + 1,
            Cmd::Inline(k) => {
                let c = &src.comments[k as usize];
                text_width(&src.text[c.start as usize..c.end as usize])
            }
            Cmd::As => 2,
            Cmd::Pad(n) => n,
            Cmd::Space | Cmd::Line | Cmd::Pack | Cmd::Wrap { .. } | Cmd::Follow { .. } => 1,
            Cmd::Hard | Cmd::Blank | Cmd::Own(_) | Cmd::Trail(_) | Cmd::Raw(..) | Cmd::Group { force: true, .. } => {
                return None
            }
            Cmd::Nop | Cmd::Chain { .. } | Cmd::Soft | Cmd::Group { .. } | Cmd::Item { .. } | Cmd::GroupEnd | Cmd::WrapEnd | Cmd::Indent | Cmd::Dedent => 0,
        };
    }
    Some(w)
}

/// Scratch memory, reused between statements.
#[derive(Default)]
pub struct Printer {
    width: Vec<u32>,
    hard: Vec<u32>,
    trail: Vec<u32>,
    next_break: Vec<u32>,
    /// For every `Pack`, the end of the item behind it.
    item_end: Vec<u32>,
    prev_break: Vec<u32>,
    /// Whether the open groups are broken, and by how much their level was raised.
    modes: Vec<(bool, u32)>,
    /// Whether they are broken, and whether together with others in `apart`.
    wraps: Vec<(bool, bool)>,
    /// The `case`s of `Follow`s that are all broken, because one of them is.
    together: Vec<u32>,
    /// The `Wrap`s of operators that are all broken, empty if there are none.
    apart: Vec<bool>,
    pending: Vec<u32>,
    /// Template tags like `{% if x %}` and the indentation level of their lines.
    tags: Vec<(u32, u32)>,
}

pub struct Source<'a> {
    pub text: &'a [u8],
    pub tokens: &'a [Token],
    pub comments: &'a [Comment],
}

impl<'a> Source<'a> {
    /// The text that is written for token `k`.
    #[inline(never)]
    fn sub(&self, k: u32, sub: Sub) -> &'a [u8] {
        let t = &self.tokens[k as usize];
        sub.text(&self.text[t.start as usize..t.end as usize])
    }
}

/// Display width. Korean, Chinese and Japanese characters take two columns.
fn text_width(s: &[u8]) -> u32 {
    let mut w = 0;
    let mut i = 0;
    while i < s.len() {
        match s[i] {
            b'\n' => return w,
            0x00..=0x7f => {
                w += 1;
                i += 1;
            }
            0xc0..=0xdf => {
                w += 1;
                i += 2;
            }
            // U+1100 (Hangul Jamo) and U+2E80 up to U+FFFF.
            b @ 0xe0..=0xef => {
                w += if b >= 0xe3 || b == 0xe1 && s.get(i + 1) == Some(&0x84) { 2 } else { 1 };
                i += 3;
            }
            0xf0..=0xff => {
                w += 2;
                i += 4;
            }
            _ => i += 1,
        }
    }
    w
}

/// Is command `i` right behind operators that are all broken?
fn behind_apart(cmds: &[Cmd], i: usize, last_apart: bool) -> bool {
    last_apart && i > 0 && cmds[i - 1] == Cmd::WrapEnd
}

/// Does the `Indent` at `i` belong to a bracket?
fn is_bracket(cmds: &[Cmd], i: usize, src: &Source) -> bool {
    let open = cmds[..i].iter().rev().find_map(|c| match *c {
        Cmd::Trail(_) | Cmd::Inline(_) | Cmd::Space => None,
        Cmd::Tok(k, _) | Cmd::Sub(k, ..) => Some(matches!(src.text[src.tokens[k as usize].start as usize], b'(' | b'[' | b'<')),
        _ => Some(false),
    });
    cmds.get(i + 1) == Some(&Cmd::Soft) && open == Some(true)
}

fn is_closing(line: &[u8]) -> bool {
    let word = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_';
    matches!(line.first(), Some(b')' | b']'))
        || line.len() >= 3 && line[..3].eq_ignore_ascii_case(b"end") && !line[3..].first().is_some_and(word)
}

struct Out<'o> {
    buf: &'o mut Vec<u8>,
    col: u32,
    /// Indentation level to write before the next text.
    bol: Option<u32>,
    /// Indentation level of the current line and the offset of its text.
    line: (u32, usize),
    newline: &'static [u8],
    opts: &'o Options,
}

impl Out<'_> {
    fn indent_width(&self, level: u32) -> u32 {
        level * self.opts.indent_width
    }

    fn start(&mut self) {
        if let Some(level) = self.bol.take() {
            if self.opts.use_tabs {
                self.buf.resize(self.buf.len() + level as usize, b'\t');
            } else {
                self.buf.resize(self.buf.len() + self.indent_width(level) as usize, b' ');
            }
            self.line = (level, self.buf.len());
        }
    }

    #[inline(never)]
    fn text(&mut self, s: &[u8], case: Case) {
        self.start();
        let from = self.buf.len();
        self.buf.extend_from_slice(s);
        match case {
            Case::Upper => self.buf[from..].make_ascii_uppercase(),
            Case::Lower => self.buf[from..].make_ascii_lowercase(),
            Case::Preserve => {}
        }
        if let Some(nl) = s.iter().rposition(|b| *b == b'\n') {
            self.col = text_width(&s[nl + 1..]);
        } else {
            self.col += text_width(s);
        }
    }

    /// Is this the last line of an expression from `level` that was broken in front of an
    /// operator, and not one that ends with a parenthesis or `END` on a line of its own?
    fn behind_operator(&self, level: u32) -> bool {
        let text = &self.buf[self.line.1.min(self.buf.len())..];
        self.bol.is_none() && self.line.0 > level && !is_closing(text)
    }

    /// Does the current line start with a closing parenthesis or `END` at `level`?
    fn behind_closing(&self, level: u32) -> bool {
        self.bol.is_none() && self.line.0 == level && is_closing(&self.buf[self.line.1.min(self.buf.len())..])
    }

    fn space(&mut self) {
        if self.bol.is_none() {
            self.buf.push(b' ');
            self.col += 1;
        }
    }

    fn newline(&mut self, level: u32) {
        if self.bol.is_none() {
            while self.buf.last() == Some(&b' ') {
                self.buf.pop();
            }
            self.buf.extend_from_slice(self.newline);
        }
        self.bol = Some(level);
        self.col = self.indent_width(level);
    }
}

impl Printer {
    #[inline(never)]
    fn measure(&mut self, cmds: &[Cmd], src: &Source) {
        let n = cmds.len();
        for v in [&mut self.width, &mut self.hard, &mut self.trail, &mut self.next_break, &mut self.prev_break, &mut self.item_end] {
            v.clear();
            v.resize(n + 1, 0);
        }
        let (mut w, mut h, mut t, mut last) = (0, 0, 0, 0);
        for (i, c) in cmds.iter().enumerate() {
            self.width[i] = w;
            self.hard[i] = h;
            self.trail[i] = t;
            self.prev_break[i] = last;
            match *c {
                Cmd::Tok(k, _) => {
                    let t = &src.tokens[k as usize];
                    w += text_width(&src.text[t.start as usize..t.end as usize]);
                }
                Cmd::Inline(k) => {
                    let c = &src.comments[k as usize];
                    w += text_width(&src.text[c.start as usize..c.end as usize]);
                }
                Cmd::Sub(k, _, sub) => w += src.sub(k, sub).len() as u32,
                Cmd::Last(k, _, sub) => w += text_width(src.sub(k, sub)) + 1,
                Cmd::Raw(from, to) => {
                    let text = &src.text[from as usize..to as usize];
                    w += text_width(text);
                    h += text.contains(&b'\n') as u32;
                }
                Cmd::Pad(n) => w += n,
                Cmd::As => w += 2,
                Cmd::Space | Cmd::Follow { .. } | Cmd::Wrap { tail: STAYS, .. } => w += 1,
                Cmd::Line | Cmd::Pack | Cmd::Wrap { .. } => {
                    w += 1;
                    last = i as u32;
                }
                Cmd::Soft => last = i as u32,
                Cmd::Hard | Cmd::Blank | Cmd::Own(_) => {
                    h += 1;
                    last = i as u32;
                }
                Cmd::Group { force: true, .. } => h += 1,
                Cmd::Trail(_) => t += 1,
                _ => {}
            }
        }
        self.width[n] = w;
        self.hard[n] = h;
        self.trail[n] = t;
        self.prev_break[n] = last;
        let mut next = n as u32;
        self.next_break[n] = next;
        // Ends of items, one for each open group.
        let mut ends = vec![next];
        for i in (0..n).rev() {
            if !matches!(cmds[i], Cmd::Wrap { tail: STAYS, .. }) && matches!(
                cmds[i],
                Cmd::Line | Cmd::Soft | Cmd::Pack | Cmd::Wrap { .. } | Cmd::Hard | Cmd::Blank | Cmd::Own(_)
            ) {
                next = i as u32;
            }
            // `Follow` is a line break if the group in front of it is broken.
            if cmds[i] == Cmd::GroupEnd && matches!(cmds.get(i + 1), Some(Cmd::Follow { .. })) {
                next = i as u32;
            }
            self.next_break[i] = next;
            match cmds[i] {
                Cmd::GroupEnd => ends.push(i as u32),
                Cmd::Group { .. } | Cmd::Item { .. } if ends.len() > 1 => {
                    ends.pop();
                }
                Cmd::Pack | Cmd::Line | Cmd::Soft | Cmd::Hard | Cmd::Blank => {
                    let last = ends.len() - 1;
                    self.item_end[i] = std::mem::replace(&mut ends[last], i as u32);
                }
                _ => {}
            }
        }
    }

    /// Width from command `from` through the first possible break at or after `to`.
    fn span(&self, from: usize, to: usize) -> u32 {
        self.width[self.next_break[to] as usize] - self.width[from]
    }

    fn must_break(&self, from: usize, to: usize) -> bool {
        // A `--` comment ends the line, so a later break in the group has to be real.
        let last = self.prev_break[to] as usize;
        self.hard[to] > self.hard[from] || last > from && self.trail[last] > self.trail[from]
    }

    /// Marks the `Wrap`s of the operators from command `at` through `end` if they do not
    /// fit in the line from `col` on. `below` is the indentation of the next line.
    #[inline(never)]
    fn break_chain(&mut self, cmds: &[Cmd], at: usize, end: usize, col: u32, below: u32, max: u32) {
        // An operand on several lines does not break the others apart.
        if self.must_break(at, end) || col + self.span(at, end) <= max {
            return;
        }
        let mut wraps = Vec::new();
        let mut i = at + 1;
        while i < end {
            if let Cmd::Wrap { end, .. } = cmds[i] {
                wraps.push(i);
                i = end as usize;
            }
            i += 1;
        }
        // A single operand is better broken itself if the next line is too short as well.
        if wraps.len() > 1 || below + self.span(at, end) - 1 <= max {
            self.apart.resize(cmds.len(), false);
            wraps.into_iter().for_each(|i| self.apart[i] = true);
        }
    }

    /// Lines `{% endif %}` and `{% else %}` up with their `{% if %}` if they start a line.
    #[inline(never)]
    fn align_tag(&mut self, out: &mut Out, src: &Source, cmds: &[Cmd], k: u32) {
        let tag = src.comments[k as usize].tag;
        if tag == k {
        } else if tag > k && tag != NO_TAG {
            self.tags.push((k, out.bol.unwrap_or(out.line.0)));
        } else if out.bol.is_some() {
            let first = || cmds.iter().find_map(|c| if let Cmd::Tok(k, _) = *c { Some(k) } else { None });
            let level = match self.tags.iter().rfind(|(i, _)| *i == tag) {
                Some((_, level)) => *level,
                // It is in front of the statement.
                None if tag == NO_TAG => 0,
                None if first().is_some_and(|t| src.comments[tag as usize].start < src.tokens[t as usize].start) => 0,
                None => return,
            };
            out.bol = Some(level);
            out.col = out.indent_width(level);
        }
    }

    #[inline(never)]
    fn flush(&mut self, out: &mut Out, src: &Source, level: u32) {
        for (n, k) in std::mem::take(&mut self.pending).into_iter().enumerate() {
            let c = &src.comments[k as usize];
            if n > 0 {
                out.newline(level);
            }
            out.space();
            out.text(&src.text[c.start as usize..c.end as usize], Case::Preserve);
        }
    }

    /// Prints `cmds` at indentation 0, appending to `buf`.
    // Not inlined, like the others here, to keep functions small enough for Java's
    // compiler (see the `jar` profile).
    #[inline(never)]
    pub fn print(
        &mut self,
        cmds: &[Cmd],
        src: &Source,
        opts: &Options,
        newline: &'static [u8],
        buf: &mut Vec<u8>,
    ) {
        self.measure(cmds, src);
        self.together.clear();
        let from = buf.len();
        // Again if one branch of a CASE turned out to be broken, for the others.
        for _ in 0..MAX_PASSES {
            buf.truncate(from);
            if !self.pass(cmds, src, opts, newline, buf) || !opts.break_all_then {
                break;
            }
        }
    }

    /// Returns whether `together` has changed.
    #[inline(never)]
    fn pass(
        &mut self,
        cmds: &[Cmd],
        src: &Source,
        opts: &Options,
        newline: &'static [u8],
        buf: &mut Vec<u8>,
    ) -> bool {
        self.modes.clear();
        self.wraps.clear();
        self.apart.clear();
        self.pending.clear();
        self.tags.clear();
        let mut again = false;
        let max = opts.line_width;
        let mut level = 0u32;
        let mut out = Out { buf, col: 0, bol: Some(0), line: (0, 0), newline, opts };
        // Whether the innermost group is broken.
        let mut broken = true;
        let mut last_broken = false;
        let mut last_apart = false;
        // `AS` that is added follows the first keyword if the case is preserved.
        let lower = match opts.keyword_case {
            Case::Upper => false,
            Case::Lower => true,
            Case::Preserve => {
                let first = cmds.iter().find_map(|c| if let Cmd::Tok(k, _) = *c { Some(k) } else { None });
                first.is_some_and(|k| src.text[src.tokens[k as usize].start as usize].is_ascii_lowercase())
            }
        };

        for (i, c) in cmds.iter().enumerate() {
            let brk = match *c {
                Cmd::Nop => false,
                Cmd::Tok(k, case) => {
                    let t = &src.tokens[k as usize];
                    out.text(&src.text[t.start as usize..t.end as usize], case);
                    false
                }
                Cmd::Sub(k, case, sub) => {
                    out.text(src.sub(k, sub), case);
                    false
                }
                Cmd::Last(k, case, sub) => {
                    out.text(src.sub(k, sub), case);
                    out.text(b";", Case::Preserve);
                    false
                }
                Cmd::As => {
                    out.text(b"AS", if lower { Case::Lower } else { Case::Upper });
                    false
                }
                Cmd::Inline(k) => {
                    self.align_tag(&mut out, src, cmds, k);
                    let c = &src.comments[k as usize];
                    out.text(&src.text[c.start as usize..c.end as usize], Case::Preserve);
                    false
                }
                Cmd::Trail(k) => {
                    self.pending.push(k);
                    false
                }
                Cmd::Own(k) => {
                    if out.bol.is_none() || !self.pending.is_empty() {
                        self.flush(&mut out, src, level);
                        out.newline(level);
                    }
                    self.align_tag(&mut out, src, cmds, k);
                    let c = &src.comments[k as usize];
                    out.text(&src.text[c.start as usize..c.end as usize], Case::Preserve);
                    true
                }
                Cmd::Raw(from, to) => {
                    // The text starts with its own indentation.
                    out.bol = out.bol.map(|_| 0);
                    out.text(&src.text[from as usize..to as usize], Case::Preserve);
                    false
                }
                Cmd::Pad(n) => {
                    (0..n).for_each(|_| out.space());
                    false
                }
                Cmd::Space => {
                    out.space();
                    false
                }
                Cmd::Line => {
                    if !broken {
                        out.space();
                    }
                    broken
                }
                Cmd::Soft => broken,
                Cmd::Hard => true,
                Cmd::Blank => {
                    self.flush(&mut out, src, level);
                    out.newline(level);
                    out.buf.extend_from_slice(newline);
                    false
                }
                Cmd::Pack => {
                    let b = broken && (!self.pending.is_empty() || {
                        let end = self.item_end[i] as usize;
                        // Nothing follows an item on several lines, which ends like `), `.
                        let behind_broken = last_broken && i > 1 && cmds[i - 2] == Cmd::GroupEnd;
                        behind_broken || self.must_break(i, end) || out.col + self.span(i, end) > max
                    });
                    if !b {
                        out.space();
                    }
                    b
                }
                Cmd::Group { end, force } => {
                    self.modes.push((broken, 0));
                    if broken {
                        broken = force
                            || self.must_break(i, end as usize)
                            || out.col + self.span(i, end as usize) > max;
                    }
                    false
                }
                Cmd::Item { end } => {
                    self.modes.push((broken, 0));
                    let end = end as usize;
                    let comma = matches!(cmds.get(end + 1), Some(Cmd::Tok(..)));
                    let width = self.width[end] - self.width[i] + comma as u32;
                    broken = broken && (self.must_break(i, end) || out.indent_width(level) + width > max);
                    false
                }
                Cmd::GroupEnd => {
                    last_broken = broken;
                    let raised;
                    (broken, raised) = self.modes.pop().unwrap_or((true, 0));
                    level -= raised;
                    false
                }
                Cmd::Follow { end, indent, after, case } => {
                    let end = end as usize;
                    let closed = after == After::Condition
                        && self.pending.is_empty()
                        && !opts.break_closing_then
                        && out.behind_closing(level)
                        // Or else on the next line if it fits there.
                        && (self.must_break(i, end)
                            || out.col + self.span(i, end) <= max
                            || out.indent_width(level + indent as u32) + self.span(i, end) - 1 > max);
                    let b = broken && !closed && {
                        let own = !self.pending.is_empty()
                            || last_broken
                            || opts.break_then
                            || self.must_break(i, end)
                            || out.col + self.span(i, end) > max;
                        let together = case > 0 && opts.break_all_then && self.together.contains(&case);
                        if own && !together && case > 0 && after != After::Else {
                            self.together.push(case);
                            again = true;
                        }
                        own || together
                    };
                    let indent = b && indent;
                    self.wraps.push((indent, false));
                    if indent {
                        level += 1;
                    } else if !b {
                        out.space();
                    }
                    b
                }
                Cmd::Chain { end } => {
                    if broken && opts.break_operators {
                        // The first operand can be a chain that is broken.
                        let col = if behind_apart(cmds, i, last_apart) { u32::MAX / 2 } else { out.col };
                        self.break_chain(cmds, i, end as usize, col, out.indent_width(level + 1), max);
                    }
                    false
                }
                Cmd::Wrap { end, tail, alias } => {
                    let apart = broken && self.apart.get(i) == Some(&true);
                    // `= 1` behind the last of several operands would look like a part of it.
                    let mut b = apart || broken && !alias && behind_apart(cmds, i, last_apart);
                    if broken && !b {
                        let end = end as usize;
                        let whole = self.span(i, end);
                        if !self.pending.is_empty() || alias && out.behind_operator(level) {
                            b = true;
                        } else if tail == STAYS {
                        } else if self.must_break(i, end) {
                            b = out.col + self.span(i, i + 1) > max;
                        } else if out.col + whole > max {
                            let fits_below = out.indent_width(level + 1) + whole - 1 <= max;
                            // Or else at least all in front of `OVER (`.
                            let head = if tail > 0 { self.span(i, tail as usize) } else { 0 };
                            b = fits_below
                                || out.col + self.span(i, i + 1) > max
                                || out.col + head > max && out.indent_width(level + 1) + head - 1 <= max;
                        }
                    }
                    self.wraps.push((b, apart));
                    if b {
                        level += 1;
                    } else {
                        out.space();
                    }
                    b
                }
                Cmd::WrapEnd => {
                    let (b, apart) = self.wraps.pop().unwrap_or_default();
                    level -= b as u32;
                    last_apart = apart;
                    false
                }
                Cmd::Indent => {
                    // In `|| x IN (` the line is indented, but not what follows `x`.
                    if broken && out.bol.is_none() && out.line.0 > level && is_bracket(cmds, i, src) {
                        if let Some((_, raised)) = self.modes.last_mut() {
                            *raised = out.line.0 - level;
                            level = out.line.0;
                        }
                    }
                    level += 1;
                    false
                }
                Cmd::Dedent => {
                    level -= 1;
                    false
                }
            };
            if brk {
                self.flush(&mut out, src, level);
                out.newline(level);
            }
        }
        self.flush(&mut out, src, level);
        again
    }
}
