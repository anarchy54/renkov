//! Turns the parser's flat command stream into text.
//!
//! The layout model is the usual one (groups that are printed on one line if they
//! fit and are broken otherwise), but commands live in one flat vector. All widths
//! come from prefix sums, so printing is linear in the number of commands.

use crate::lexer::{Comment, Token};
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
    /// `indent` is set.
    Follow { end: u32, indent: bool },
    /// Start of a branch of a CASE expression, with the index of its `Follow` and of the
    /// next `Branch`, or 0. If one of them does not fit on one line, all are broken.
    Branch { follow: u32, next: u32, kind: Branch },
    Indent,
    Dedent,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Branch {
    First,
    Next,
    /// Is broken like the others, but does not make them break.
    Else,
}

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
            Cmd::Nop | Cmd::Branch { .. } | Cmd::Soft | Cmd::Group { .. } | Cmd::Item { .. } | Cmd::GroupEnd | Cmd::WrapEnd | Cmd::Indent | Cmd::Dedent => 0,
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
    modes: Vec<bool>,
    wraps: Vec<bool>,
    /// The `Follow`s of branches that are broken together, empty if there are none.
    together: Vec<bool>,
    pending: Vec<u32>,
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
        let closing = matches!(text.first(), Some(b')' | b']'))
            || text.len() >= 3 && text[..3].eq_ignore_ascii_case(b"end") && !text[3..].first().is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_');
        self.bol.is_none() && self.line.0 > level && !closing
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

    /// Marks all branches of a CASE expression if one of them does not fit in `max`.
    #[inline(never)]
    fn break_branches(&mut self, cmds: &[Cmd], first: usize, max: u32) {
        let mut any = false;
        let mut follows = Vec::new();
        let mut i = first;
        while let Cmd::Branch { follow, next, kind } = cmds[i] {
            let at = follow as usize;
            // It is gone if the branch is not formatted.
            if let Cmd::Follow { end, .. } = cmds[at] {
                let end = end as usize;
                any |= kind != Branch::Else
                    && (self.must_break(i, end) || self.trail[at] > self.trail[i] || self.span(i, end) > max);
                follows.push(follow);
            }
            if next == 0 {
                break;
            }
            i = next as usize;
        }
        if any {
            self.together.resize(cmds.len(), false);
            follows.into_iter().for_each(|f| self.together[f as usize] = true);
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
        self.modes.clear();
        self.wraps.clear();
        self.together.clear();
        self.pending.clear();
        let max = opts.line_width;
        let mut level = 0u32;
        let mut out = Out { buf, col: 0, bol: Some(0), line: (0, 0), newline, opts };
        // Whether the innermost group is broken.
        let mut broken = true;
        let mut last_broken = false;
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
                Cmd::Branch { kind, .. } => {
                    if kind == Branch::First && self.modes.last() == Some(&true) && opts.break_all_then {
                        self.break_branches(cmds, i, max.saturating_sub(out.indent_width(level)));
                    }
                    false
                }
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
                    self.modes.push(broken);
                    if broken {
                        broken = force
                            || self.must_break(i, end as usize)
                            || out.col + self.span(i, end as usize) > max;
                    }
                    false
                }
                Cmd::Item { end } => {
                    self.modes.push(broken);
                    let end = end as usize;
                    let comma = matches!(cmds.get(end + 1), Some(Cmd::Tok(..)));
                    let width = self.width[end] - self.width[i] + comma as u32;
                    broken = broken && (self.must_break(i, end) || out.indent_width(level) + width > max);
                    false
                }
                Cmd::GroupEnd => {
                    last_broken = broken;
                    broken = self.modes.pop().unwrap_or(true);
                    false
                }
                Cmd::Follow { end, indent } => {
                    let end = end as usize;
                    let b = broken
                        && (!self.pending.is_empty()
                            || last_broken
                            || opts.break_then
                            || self.together.get(i) == Some(&true)
                            || self.must_break(i, end)
                            || out.col + self.span(i, end) > max);
                    let indent = b && indent;
                    self.wraps.push(indent);
                    if indent {
                        level += 1;
                    } else if !b {
                        out.space();
                    }
                    b
                }
                Cmd::Wrap { end, tail, alias } => {
                    let mut b = false;
                    if broken {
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
                    self.wraps.push(b);
                    if b {
                        level += 1;
                    } else {
                        out.space();
                    }
                    b
                }
                Cmd::WrapEnd => {
                    if self.wraps.pop() == Some(true) {
                        level -= 1;
                    }
                    false
                }
                Cmd::Indent => {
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
    }
}
