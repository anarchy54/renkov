//! Recursive descent parser for Trino SQL that writes layout commands.
//!
//! There is no syntax tree: every function consumes tokens and emits them, with
//! layout commands in between. Tokens can neither be lost nor invented that way,
//! except for the `AS` in front of aliases, which is added if it is missing, and other
//! names of types (`Sub`).
//! The grammar follows `SqlBase.g4`, but is more lenient where that is harmless.

use crate::keywords::*;
use crate::lexer::{Comment, Kind, Token};
use crate::printer::{flat_width, After, Cmd, Source, Sub, STAYS};
use crate::{BreakStyle, Case, CommaStyle, Directive, ListStyle, Options, ThenStyle};

pub type R<T = ()> = Result<T, &'static str>;

/// Deeper nesting is refused instead of risking a stack overflow.
const MAX_DEPTH: u32 = 300;
pub const TOO_DEEP: &str = "nested too deeply";

/// An `AND` or `OR` chain; the indices point at commands that callers may patch.
#[derive(Clone, Copy)]
struct Chain {
    group: usize,
    indent: usize,
    dedent: usize,
}

/// How the items of a list are separated.
#[derive(Clone, Copy, PartialEq)]
enum Sep {
    /// One per line if the group is broken.
    Line,
    /// As many per line as fit.
    Pack,
    /// One per line; keeps empty lines.
    Hard,
    /// Next column of the same line.
    Column,
    /// First column of the next line.
    Row,
}

/// A part of a statement that is not formatted, for example a column or a condition.
#[derive(Clone, Copy)]
struct Unit {
    /// The comment above it.
    comment: u32,
    /// The token behind it.
    end: usize,
}

pub struct Parser<'a> {
    text: &'a [u8],
    tokens: &'a [Token],
    comments: &'a [Comment],
    opts: &'a Options,
    pub cmds: Vec<Cmd>,
    pub pos: usize,
    /// Comments below this index have been written.
    pub taken: u32,
    /// The first comment inside of the statement.
    first: u32,
    /// Indentation of the line where the statement starts.
    col: u32,
    /// Behind the last part of the statement, where comments keep the empty line above them.
    last: bool,
    /// Units of the statement with an `ignore` comment above them.
    kept: Vec<Unit>,
    /// `ignore` comments below this index belong to a unit.
    claimed: u32,
    /// The unit that starts with the `AND` or `OR` in front of the next condition.
    condition: Option<Unit>,
    depth: u32,
    /// The text ended where a token was needed.
    overrun: bool,
    /// Inside `NEAREST (...)`, where `MATCH` ends the relation.
    nearest: bool,
    /// The next `SELECT`, `FROM` or `WHERE` is part of a subquery that stays on one line if
    /// it fits (`break_subqueries` is off): it breaks together with the parentheses.
    inline: bool,
    /// The next chain has a layout of its own, so that its operands need `Item`s.
    styled: bool,
}

const STATEMENT_START: &[Kw] = &[
    SELECT, WITH, INSERT, DELETE, UPDATE, MERGE, CREATE, DROP, ALTER, DESCRIBE, PREPARE, DEALLOCATE, SHOW, USE, SET,
    EXPLAIN, ANALYZE, CALL, REFRESH, TRUNCATE, COMMENT, GRANT, REVOKE, DENY, EXECUTE, RESET, START, COMMIT, ROLLBACK,
    VALUES, DESC, FUNCTION,
];

impl<'a> Parser<'a> {
    pub fn new(text: &'a [u8], tokens: &'a [Token], comments: &'a [Comment], opts: &'a Options) -> Self {
        Parser {
            text,
            tokens,
            comments,
            opts,
            cmds: Vec::new(),
            pos: 0,
            taken: 0,
            first: 0,
            col: 0,
            last: false,
            kept: Vec::new(),
            claimed: 0,
            condition: None,
            depth: 0,
            overrun: false,
            nearest: false,
            inline: false,
            styled: false,
        }
    }

    /// Prepares for the statement at `pos`. Comments in front of it are the caller's.
    pub fn reset(&mut self, pos: usize) {
        self.cmds.clear();
        self.pos = pos;
        self.taken = self.tokens[pos].lead.1;
        self.first = self.taken;
        let line = self.text[..self.tokens[pos].start as usize].rsplit(|b| *b == b'\n').next().unwrap_or_default();
        self.col = line.iter().take_while(|b| b.is_ascii_whitespace()).count() as u32;
        self.last = false;
        self.kept.clear();
        self.claimed = self.taken;
        self.condition = None;
        self.depth = 0;
        self.overrun = false;
        self.nearest = false;
        self.inline = false;
    }

    /// Writes the semicolon at `pos`, which closes the statement.
    pub fn finish(&mut self) {
        self.last = true;
        self.comments_below();
        let lead = self.cur().lead;
        if lead.0 < lead.1 && self.taken == lead.1 {
            // Not behind the last of these comments.
            self.push(Cmd::Hard);
        }
        // Comments that are left stay in front of the semicolon.
        self.raw();
    }

    /// Writes the comments below the statement that are indented deeper than what follows.
    /// They stay indented, also if they are behind the semicolon.
    pub fn comments_below(&mut self) {
        let t = self.cur();
        let col = self.outer_col();
        self.push(Cmd::Indent);
        for c in t.lead.0.max(self.taken)..t.lead.1 {
            let comment = &self.comments[c as usize];
            if !comment.own || comment.col <= col || comment.is_tag(self.text) || self.directive(c).is_some() {
                break;
            }
            self.push(if comment.blank_before { Cmd::Blank } else { Cmd::Hard });
            self.push(if comment.line { Cmd::Trail(c) } else { Cmd::Inline(c) });
            self.taken = c + 1;
        }
        self.push(Cmd::Dedent);
    }

    /// Comments deeper than this column belong to what is in front of the current token.
    fn outer_col(&self) -> u32 {
        let t = self.cur();
        if t.kind == Kind::Eof { self.col } else { t.col }
    }

    /// Writes the tags behind the last token that close one of the statement, like
    /// `{% endif %}`. A text with tags gets no semicolon there.
    pub fn closing_tags(&mut self) {
        let comments = self.comments;
        let to = self.cur().lead.1;
        let closes = |c: &u32| (self.first..*c).contains(&comments[*c as usize].tag);
        let Some(last) = (self.taken..to).rev().find(closes) else { return };
        if (self.taken..last).any(|c| self.directive(c).is_some()) {
            return;
        }
        for c in self.taken..=last {
            let comment = &comments[c as usize];
            self.push(match comment.own {
                true if comment.blank_before => Cmd::Blank,
                true => Cmd::Hard,
                false => Cmd::Space,
            });
            self.push(if comment.line { Cmd::Trail(c) } else { Cmd::Inline(c) });
        }
        self.taken = last + 1;
    }

    // ---- looking at tokens ----

    fn at(&self, n: usize) -> &'a Token {
        &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
    }

    fn cur(&self) -> &'a Token {
        &self.tokens[self.pos]
    }

    fn kw(&self) -> Kw {
        self.cur().kw
    }

    fn is(&self, kw: Kw) -> bool {
        self.cur().kw == kw
    }

    fn is_at(&self, n: usize, kw: Kw) -> bool {
        self.at(n).kw == kw
    }

    fn any(&self, kws: &[Kw]) -> bool {
        self.any_at(0, kws)
    }

    fn any_at(&self, n: usize, kws: &[Kw]) -> bool {
        let kw = self.at(n).kw;
        kw != NO_KW && kws.contains(&kw)
    }

    fn token_text(&self, t: &Token) -> &'a [u8] {
        &self.text[t.start as usize..t.end as usize]
    }

    fn op_at(&self, n: usize, op: &str) -> bool {
        self.is_op(self.at(n), op)
    }

    fn is_op(&self, t: &Token, op: &str) -> bool {
        t.kind == Kind::Op && self.token_text(t) == op.as_bytes()
    }

    fn op(&self, op: &str) -> bool {
        self.op_at(0, op)
    }

    /// Can the token be a name?
    fn name_at(&self, n: usize) -> bool {
        let t = self.at(n);
        t.kind == Kind::Quoted || t.kind == Kind::Word && !is_reserved(t.kw)
    }

    fn at_end(&self) -> bool {
        self.cur().kind == Kind::Eof || self.op(";")
    }

    /// Does the statement end here, with or without a semicolon?
    pub fn at_statement_end(&self) -> bool {
        self.at_end()
            || self.cur().newlines > 0
                && (self.any(STATEMENT_START) || self.op("@") || self.text[self.cur().start as usize] == b'{')
    }

    fn had_blank(&self, n: usize) -> bool {
        let t = self.at(n);
        if t.lead.0 < t.lead.1 {
            self.comments[t.lead.0 as usize].blank_before
        } else {
            t.newlines > 1
        }
    }

    /// Is there a comment that has to go on its own line in front of the token?
    fn own_comment(&self) -> bool {
        let t = self.cur();
        (t.lead.0.max(self.taken)..t.lead.1).any(|c| self.comments[c as usize].own)
    }

    fn line_comment_behind_previous(&self) -> bool {
        let t = &self.tokens[self.pos - 1].trail;
        (t.0..t.1).any(|c| self.comments[c as usize].line)
    }

    // ---- parts that are not formatted ----

    fn directive(&self, c: u32) -> Option<Directive> {
        let c = &self.comments[c as usize];
        Directive::parse(&self.text[c.start as usize..c.end as usize])
    }

    /// Starts a unit at the current token if there is an `ignore` comment above it that
    /// does not belong to a larger unit. `keep` ends it.
    fn claim(&mut self) -> Option<Unit> {
        let lead = self.cur().lead;
        let from = lead.0.max(self.claimed);
        if from >= lead.1 {
            return None;
        }
        self.claimed = lead.1;
        let ignore = |c: &u32| self.comments[*c as usize].own && self.directive(*c) == Some(Directive::Ignore);
        let comment = (from..lead.1).find(ignore)?;
        Some(Unit { comment, end: self.pos })
    }

    fn keep(&mut self, unit: Option<Unit>) {
        if let Some(unit) = unit {
            self.kept.push(Unit { end: self.pos, ..unit });
        }
    }

    /// Runs `f`, which writes something that can be ignored on its own.
    fn unit<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let unit = self.claim();
        let result = f(self)?;
        self.keep(unit);
        Ok(result)
    }

    /// Adds a semicolon to a statement that has none, unless its end is ignored.
    pub fn add_semicolon(&mut self) {
        let last = self.pos as u32 - 1;
        if self.is_op(&self.tokens[last as usize], ";") {
            return;
        }
        for c in self.cmds.iter_mut().rev() {
            match *c {
                Cmd::Tok(k, case) if k == last => {
                    *c = Cmd::Last(k, case, Sub::No);
                    return;
                }
                Cmd::Sub(k, case, sub) if k == last => {
                    *c = Cmd::Last(k, case, sub);
                    return;
                }
                Cmd::Tok(..) | Cmd::Sub(..) => return,
                _ => {}
            }
        }
    }

    /// Puts the source text of all ignored units and of `regions`, pairs of `ignore-start`
    /// and `ignore-end` comments, in place of their commands. `from` is the first comment
    /// inside of the statement. Returns whether that was possible for all of them.
    #[inline(never)]
    pub fn write_ignored(&mut self, from: u32, regions: &[(u32, u32)]) -> bool {
        let mut raw: Vec<(u32, u32)> = Vec::new();
        for c in &self.cmds {
            if let Cmd::Raw(from, to) = *c {
                raw.push((from, to));
            }
        }
        for c in from..self.taken {
            let inside = |raw: &[(u32, u32)], c: u32| {
                let start = self.comments[c as usize].start;
                raw.iter().position(|r| r.0 <= start && start < r.1)
            };
            let (unit, region_end) = match self.directive(c) {
                Some(Directive::Ignore) => match (inside(&raw, c), self.kept.iter().find(|u| u.comment == c)) {
                    (Some(_), _) => continue,
                    (None, Some(unit)) => (Some(*unit), None),
                    (None, None) => return false,
                },
                Some(Directive::Start) => match regions.iter().find(|r| r.0 == c) {
                    // An `ignore-start` inside of another region.
                    None => continue,
                    Some(&(_, end)) => match (inside(&raw, c), inside(&raw, end)) {
                        (None, None) => (None, Some(end)),
                        (a, b) if a == b => continue,
                        _ => return false,
                    },
                },
                _ => continue,
            };
            let Some(start) = self.cmds.iter().position(|cmd| *cmd == Cmd::Own(c)) else { return false };
            let (end, text_end) = match (unit, region_end) {
                (Some(unit), _) => {
                    let last = unit.end as u32 - 1;
                    let end = self.cmds.iter().position(|cmd| matches!(*cmd, Cmd::Tok(k, _) | Cmd::Sub(k, ..) if k == last));
                    (end.map(|e| e + 1), self.tokens[last as usize].end as usize)
                }
                (_, Some(comment)) => {
                    let end = self.cmds.iter().position(|cmd| *cmd == Cmd::Own(comment));
                    let line = self.comments[comment as usize].start as usize;
                    let line = self.text[..line].iter().rposition(|b| *b == b'\n').unwrap_or(0);
                    (end, if line > 0 && self.text[line - 1] == b'\r' { line - 1 } else { line })
                }
                _ => (None, 0),
            };
            let Some(end) = end.filter(|e| *e > start) else { return false };
            let text_start = self.line_below(c) as usize;
            if text_start >= text_end {
                continue;
            }
            self.erase(start + 1, end);
            let Some(slot) = (start + 1..end).find(|i| self.cmds[*i] == Cmd::Nop) else { return false };
            let text = (text_start as u32, text_end as u32);
            self.cmds[slot] = Cmd::Raw(text.0, text.1);
            raw.push(text);
        }
        true
    }

    /// Start of the line below comment `c`.
    fn line_below(&self, c: u32) -> u32 {
        let end = self.comments[c as usize].end;
        end + self.text[end as usize..].iter().position(|b| *b == b'\n').map_or(0, |n| n as u32 + 1)
    }

    /// Removes the commands `from..to`, except for layout that begins before or ends
    /// after them.
    fn erase(&mut self, from: usize, to: usize) {
        // Positions of what is open.
        let (mut groups, mut wraps, mut indents) = (Vec::new(), Vec::new(), Vec::new());
        for i in from..to {
            let open = match self.cmds[i] {
                Cmd::Group { .. } | Cmd::Item { .. } => {
                    groups.push(i);
                    continue;
                }
                Cmd::Wrap { .. } | Cmd::Follow { .. } => {
                    wraps.push(i);
                    continue;
                }
                Cmd::Indent => {
                    indents.push(i);
                    continue;
                }
                Cmd::GroupEnd => &mut groups,
                Cmd::WrapEnd => &mut wraps,
                Cmd::Dedent => &mut indents,
                _ => {
                    self.cmds[i] = Cmd::Nop;
                    continue;
                }
            };
            // The end of something from before stays.
            if let Some(start) = open.pop() {
                self.cmds[start] = Cmd::Nop;
                self.cmds[i] = Cmd::Nop;
            }
        }
        // The other two only have an effect behind the erased text, but a wrap would break
        // the line inside of it.
        let mut depth = 0;
        for i in to..self.cmds.len() {
            if wraps.is_empty() {
                break;
            }
            match self.cmds[i] {
                Cmd::Wrap { .. } | Cmd::Follow { .. } => depth += 1,
                Cmd::WrapEnd if depth > 0 => depth -= 1,
                Cmd::WrapEnd => {
                    self.cmds[i] = Cmd::Nop;
                    self.cmds[wraps.pop().unwrap()] = Cmd::Nop;
                }
                _ => {}
            }
        }
    }

    // ---- writing commands ----

    fn push(&mut self, c: Cmd) -> usize {
        self.cmds.push(c);
        self.cmds.len() - 1
    }

    fn sp(&mut self) {
        self.cmds.push(Cmd::Space);
    }

    fn line(&mut self) {
        self.cmds.push(Cmd::Line);
    }

    /// Starts a group with the current token. Comments in front of it stay outside,
    /// so that they do not break the group.
    fn open(&mut self) -> usize {
        let t = self.cur();
        if t.lead.0 != t.lead.1 {
            self.write_lead(t.lead);
        }
        self.open_bare()
    }

    /// Starts a group with a layout command.
    fn open_bare(&mut self) -> usize {
        self.push(Cmd::Group { end: 0, force: false })
    }

    fn close(&mut self, group: usize, force: bool) {
        let end = self.push(Cmd::GroupEnd) as u32;
        self.cmds[group] = Cmd::Group { end, force };
    }

    fn wrap(&mut self) -> usize {
        self.push(Cmd::Wrap { end: 0, tail: 0, alias: false })
    }

    fn unwrap(&mut self, wrap: usize) {
        let end = self.push(Cmd::WrapEnd) as u32;
        let tail = if self.behind_call_suffix() {
            let open = self.tokens[self.pos - 1].pair;
            let inside = self.cmds[wrap..].iter().rposition(|c| matches!(*c, Cmd::Tok(k, _) if k == open));
            inside.map_or(0, |n| wrap + n)
        } else {
            0
        };
        self.cmds[wrap] = Cmd::Wrap { end, tail: tail as u32, alias: false };
    }

    fn write_lead(&mut self, lead: (u32, u32)) {
        for c in lead.0.max(self.taken)..lead.1 {
            if self.comments[c as usize].own {
                if self.last && self.comments[c as usize].blank_before {
                    self.push(Cmd::Blank);
                }
                self.push(Cmd::Own(c));
            } else {
                self.push(Cmd::Inline(c));
                self.sp();
            }
        }
        self.taken = self.taken.max(lead.1);
    }

    fn write_trail(&mut self, trail: (u32, u32)) {
        for c in trail.0..trail.1 {
            if self.comments[c as usize].line {
                self.push(Cmd::Trail(c));
            } else {
                self.sp();
                self.push(Cmd::Inline(c));
            }
        }
        self.taken = self.taken.max(trail.1);
    }

    /// Writes the current token and moves on.
    fn tok(&mut self, case: Case) {
        self.tok_as(case, Sub::No);
    }

    /// Writes `sub` in place of the current token.
    fn tok_as(&mut self, case: Case, sub: Sub) {
        let t = self.cur();
        if t.kind == Kind::Eof {
            self.overrun = true;
            return;
        }
        if t.lead.0 != t.lead.1 {
            self.write_lead(t.lead);
        }
        // The names in templates like `${Type}` are not SQL.
        let case = if t.kind == Kind::Word && !self.token_text(t).contains(&b'{') { case } else { Case::Preserve };
        let k = self.pos as u32;
        self.push(if sub == Sub::No { Cmd::Tok(k, case) } else { Cmd::Sub(k, case, sub) });
        if t.trail.0 != t.trail.1 {
            self.write_trail(t.trail);
        }
        self.pos += 1;
    }

    fn raw(&mut self) {
        self.tok(Case::Preserve);
    }

    /// Writes the current token as a keyword.
    fn key(&mut self) {
        self.tok(self.opts.keyword_case);
    }

    fn expect(&mut self, kw: Kw) -> R {
        if !self.is(kw) {
            return Err(text(kw));
        }
        self.key();
        Ok(())
    }

    fn expect_op(&mut self, op: &'static str) -> R {
        if !self.op(op) {
            return Err(op);
        }
        self.raw();
        Ok(())
    }

    /// Writes ` KW` for each of the keywords.
    fn sp_keys(&mut self, kws: &[Kw]) -> R {
        for kw in kws {
            self.sp();
            self.expect(*kw)?;
        }
        Ok(())
    }

    /// Writes ` KW KW` if the tokens ahead are exactly these keywords.
    fn opt(&mut self, kws: &[Kw]) -> bool {
        let found = kws.iter().enumerate().all(|(n, kw)| self.is_at(n, *kw));
        if found {
            for _ in kws {
                self.sp();
                self.key();
            }
        }
        found
    }

    /// Writes ` KW` if the current token is one of the keywords.
    fn opt_any(&mut self, kws: &[Kw]) -> bool {
        let found = self.any(kws);
        if found {
            self.sp();
            self.key();
        }
        found
    }

    fn name(&mut self) -> R {
        if !self.name_at(0) {
            return Err("name");
        }
        self.raw();
        Ok(())
    }

    fn sp_name(&mut self) -> R {
        self.sp();
        self.name()
    }

    fn qualified_name(&mut self) -> R {
        self.name()?;
        while self.op(".") {
            self.raw();
            // Lenient: `schema.table` where the table is a reserved word.
            if self.cur().kind == Kind::Word {
                self.raw();
            } else {
                self.name()?;
            }
        }
        Ok(())
    }

    fn sp_qualified_name(&mut self) -> R {
        self.sp();
        self.qualified_name()
    }

    fn string(&mut self) -> R {
        // Templates may stand for any literal.
        if self.cur().kind != Kind::Str && !self.is_template() {
            return Err("string");
        }
        self.raw();
        if self.is(UESCAPE) {
            self.sp();
            self.key();
            self.sp();
            self.string()?;
        }
        Ok(())
    }

    /// Is one of the comments a template tag like `{% if x %}`?
    fn has_tag(&self, comments: std::ops::Range<u32>) -> bool {
        comments.into_iter().any(|c| self.comments[c as usize].is_tag(self.text))
    }

    fn is_template(&self) -> bool {
        self.is_template_token(self.cur())
    }

    fn is_template_token(&self, t: &Token) -> bool {
        t.kind == Kind::Word && matches!(self.text[t.start as usize], b'$' | b'{')
    }

    fn sp_string(&mut self) -> R {
        self.sp();
        self.string()
    }

    fn deeper<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(TOO_DEEP);
        }
        let r = f(self);
        self.depth -= 1;
        r
    }

    // ---- lists ----

    /// Writes a comma and the break around it. Comments stay next to their item.
    fn comma(&mut self, sep: Sep) {
        let blank = sep == Sep::Hard && (self.had_blank(0) || self.had_blank(1));
        let t = self.cur();
        let brk = match sep {
            _ if blank => Cmd::Blank,
            Sep::Line => Cmd::Line,
            Sep::Pack => Cmd::Pack,
            Sep::Hard | Sep::Row => Cmd::Hard,
            Sep::Column => Cmd::Pad(1),
        };
        let own = (t.lead.0.max(self.taken), t.lead.1);
        let has_trail = t.trail.0 != t.trail.1;
        let ignore =
            |p: &Self, c: u32| p.comments[c as usize].own && p.directive(c).is_some_and(|d| d.is_ignore());
        if (own.0..own.1).any(|c| ignore(self, c)) {
            // The comma starts something that is ignored, or follows it.
            self.write_lead(own);
            self.push(Cmd::Tok(self.pos as u32, Case::Preserve));
            self.write_trail(t.trail);
            self.sp();
            self.pos += 1;
            return;
        }
        let next = self.at(1).lead;
        let leading = self.opts.comma_style == CommaStyle::Leading
            && matches!(sep, Sep::Line | Sep::Hard)
            // The comma must not cross `{% endif %}`, and a comment to ignore the item stays above it.
            && !self.has_tag(t.trail.0..next.1)
            && !(next.0..next.1).any(|c| ignore(self, c));
        if !leading && self.has_tag(own.0..own.1) {
            // Nor must it cross `{% if x %}`.
            self.push(brk);
            self.write_lead(own);
            if self.cmds.last() == Some(&Cmd::Space) {
                self.cmds.pop();
            }
            self.push(Cmd::Tok(self.pos as u32, Case::Preserve));
            if has_trail {
                self.write_trail(t.trail);
                self.push(brk);
            } else {
                self.sp();
            }
            self.taken = self.taken.max(t.trail.1);
            self.pos += 1;
            return;
        }
        self.taken = self.taken.max(t.lead.1);
        if leading {
            if has_trail {
                self.write_trail(t.trail);
            }
            self.push(if brk == Cmd::Line { Cmd::Soft } else { brk });
            self.taken = own.0;
            self.write_lead(own);
            // Comments above the item stay above the line with its comma.
            if let Some(last) = (next.0..next.1).rev().find(|c| self.comments[*c as usize].own) {
                self.write_lead((next.0, last + 1));
            }
            self.push(Cmd::Tok(self.pos as u32, Case::Preserve));
            self.sp();
        } else {
            self.push(Cmd::Tok(self.pos as u32, Case::Preserve));
            if has_trail {
                self.write_trail(t.trail);
            }
            self.push(brk);
            self.taken = own.0;
            self.write_lead(own);
        }
        self.taken = self.taken.max(t.trail.1);
        self.pos += 1;
    }

    /// `item (, item)*`; returns the number of items.
    fn list(&mut self, sep: Sep, item: impl Fn(&mut Self) -> R) -> R<usize> {
        let mut n = 1;
        self.unit(&item)?;
        while self.op(",") {
            self.next_item(sep, &item)?;
            n += 1;
        }
        Ok(n)
    }

    /// The comment right above the current token, the first of a list, that sets the
    /// layout of the list.
    fn list_style(&self) -> Option<(u32, ListStyle)> {
        let lead = self.cur().lead;
        (lead.0..lead.1).rev().find_map(|i| {
            let c = &self.comments[i as usize];
            match Directive::parse(&self.text[c.start as usize..c.end as usize]) {
                Some(Directive::List(style)) if c.own => Some((i, style)),
                _ => None,
            }
        })
    }

    /// `list` in the layout of a comment, or with `sep` if there is none. Returns the
    /// number of items.
    fn styled_list(&mut self, sep: Sep, item: impl Fn(&mut Self) -> R) -> R<usize> {
        // The comment breaks the group around the list, so that `Line` is a line break.
        match self.list_style() {
            None => self.list(sep, item),
            Some((_, ListStyle::Fill)) => self.list(Sep::Pack, item),
            Some((_, ListStyle::Columns(1))) => self.list(Sep::Line, item),
            Some((_, ListStyle::Columns(n))) => self.columns(n, item),
            Some((comment, ListStyle::Keep)) => self.kept_list(comment, item),
        }
    }

    /// A list with `columns` aligned items per line. Comments that need the rest of the
    /// line or one of their own end the line early.
    fn columns(&mut self, columns: usize, item: impl Fn(&mut Self) -> R) -> R<usize> {
        // An item that fits on a line of its own is not broken, even at the end of a line.
        let item = |p: &mut Self| {
            let start = p.open_bare();
            item(p)?;
            let end = p.push(Cmd::GroupEnd) as u32;
            p.cmds[start] = Cmd::Item { end };
            Ok(())
        };
        // Column, start and end of the items that others follow on the same line.
        let mut cells: Vec<(usize, usize, usize)> = Vec::new();
        self.write_lead(self.cur().lead);
        let (mut n, mut column, mut start) = (1, 0, self.cmds.len());
        self.unit(&item)?;
        while self.op(",") {
            let unit = self.claim();
            let comments = self.tokens[self.pos - 1].trail.0..self.at(1).lead.1;
            let comment = self.comments[comments.start as usize..comments.end as usize].iter().any(|c| c.line || c.own);
            if comment || column + 1 == columns {
                self.comma(Sep::Row);
                column = 0;
                start = self.cmds.len();
            } else {
                let from = self.cmds.len();
                self.comma(Sep::Column);
                let pad = from + self.cmds[from..].iter().position(|c| matches!(c, Cmd::Pad(_))).unwrap_or(0);
                cells.push((column, start, pad));
                column += 1;
                start = pad + 1;
            }
            self.unit(&item)?;
            self.keep(unit);
            n += 1;
        }
        let src = Source { text: self.text, tokens: self.tokens, comments: self.comments };
        let widths: Option<Vec<u32>> = cells.iter().map(|c| flat_width(&self.cmds[c.1..c.2], &src)).collect();
        // Nothing is aligned if an item needs several lines.
        if let Some(widths) = widths {
            let mut max = vec![0; columns.min(n)];
            for (cell, w) in cells.iter().zip(&widths) {
                max[cell.0] = w.max(&max[cell.0]).to_owned();
            }
            for (cell, w) in cells.iter().zip(&widths) {
                self.cmds[cell.2] = Cmd::Pad(max[cell.0] - w + 1);
            }
        }
        Ok(n)
    }

    /// Writes the source text of a list from the line below `comment` on.
    fn kept_list(&mut self, comment: u32, item: impl Fn(&mut Self) -> R) -> R<usize> {
        self.write_lead((self.cur().lead.0, comment + 1));
        let from = self.cmds.len();
        let n = self.list(Sep::Line, item)?;
        self.cmds.truncate(from);
        self.push_source(comment);
        Ok(n)
    }

    /// The source text from the line below `comment` to here.
    fn push_source(&mut self, comment: u32) {
        let last = &self.tokens[self.pos - 1];
        self.push(Cmd::Raw(self.line_below(comment), last.end));
        self.taken = last.lead.1;
        self.write_trail(last.trail);
    }

    /// Is there a comma in front of token `close` that is not in brackets?
    fn comma_before(&self, close: usize) -> bool {
        let mut i = self.pos;
        while i < close {
            let t = &self.tokens[i];
            if self.is_op(t, ",") {
                return true;
            }
            i = i.max(t.pair as usize) + 1;
        }
        false
    }

    /// `( item, item )`
    fn list_in_brackets(
        &mut self,
        open: &'static str,
        close: &'static str,
        sep: Sep,
        item: impl Fn(&mut Self) -> R,
    ) -> R {
        self.brackets(open, close, false, |p| p.styled_list(sep, item).map(|_| false))
    }

    /// `, item`
    fn next_item(&mut self, sep: Sep, item: impl Fn(&mut Self) -> R) -> R {
        // The comment can be above the comma or above the item.
        self.unit(|p| {
            p.comma(sep);
            p.unit(&item)
        })
    }

    /// A list that is broken only if it does not fit, whatever is around it.
    fn short_list(&mut self, item: impl Fn(&mut Self) -> R) -> R {
        let g = self.open_bare();
        self.push(Cmd::Indent);
        self.list(Sep::Line, item)?;
        self.push(Cmd::Dedent);
        self.close(g, false);
        Ok(())
    }

    /// Writes the comments at the end of a block. Those behind a statement without a semicolon
    /// are left for what follows, because they are behind the one that will be added.
    fn block_end(&mut self) -> bool {
        if self.opts.add_semicolon && !self.op(";") && self.at_statement_end() {
            return false;
        }
        self.block_comments_end()
    }

    /// Writes comments that belong to the block that ends here, not to the token
    /// that follows it: commented-out items are indented deeper than that token.
    fn block_comments_end(&mut self) -> bool {
        let t = self.cur();
        if t.lead.0 == t.lead.1 {
            return false;
        }
        let closing = self.op(")") || self.op("]");
        let col = self.outer_col();
        let from = t.lead.0.max(self.taken);
        // Behind the last part of the statement an empty line above a comment stays.
        let ends = self.last || self.at_statement_end();
        let mut c = from;
        while c < t.lead.1 {
            let comment = &self.comments[c as usize];
            if !comment.own || !closing && comment.col <= col || self.is_outer_tag(c) {
                break;
            }
            if self.directive(c).is_some_and(|d| d.is_ignore()) {
                self.push(Cmd::Own(c));
            } else {
                self.push(if ends && comment.blank_before { Cmd::Blank } else { Cmd::Hard });
                self.push(if comment.line { Cmd::Trail(c) } else { Cmd::Inline(c) });
            }
            c += 1;
        }
        self.taken = self.taken.max(c);
        c > from
    }

    /// Is comment `c` a tag that does not belong to the block in front of it: one around what
    /// follows, like `{% if x %}`, or one around the statement?
    fn is_outer_tag(&self, c: u32) -> bool {
        let tag = self.comments[c as usize].tag;
        tag < self.first || tag > c && tag >= self.cur().lead.1
    }

    /// Is there something for `block_end`?
    fn block_comments(&self) -> bool {
        let t = self.cur();
        let from = t.lead.0.max(self.taken);
        from < t.lead.1
            && self.comments[from as usize].own
            && self.comments[from as usize].col > self.outer_col() && !self.is_outer_tag(from)
    }

    /// `( body )` in a group. The body may be empty.
    fn parens(&mut self, force: bool, body: impl FnOnce(&mut Self) -> R<bool>) -> R {
        self.brackets("(", ")", force, body)
    }

    fn brackets(
        &mut self,
        open: &'static str,
        close: &'static str,
        force: bool,
        body: impl FnOnce(&mut Self) -> R<bool>,
    ) -> R {
        let g = self.open();
        self.expect_op(open)?;
        if self.op(close) && !self.own_comment() {
            self.raw();
            self.close(g, false);
            return Ok(());
        }
        self.push(Cmd::Indent);
        self.push(Cmd::Soft);
        let force = if self.op(close) { true } else { self.deeper(body)? || force };
        self.block_end();
        self.push(Cmd::Dedent);
        self.push(Cmd::Soft);
        self.expect_op(close)?;
        self.close(g, force);
        Ok(())
    }

    /// `(a, b)`
    fn names(&mut self) -> R {
        self.list_in_brackets("(", ")", Sep::Line, Self::name)
    }

    /// The items behind a clause keyword: on the same line if they fit, otherwise
    /// indented below it. The second form is forced for `min_broken` or more items.
    fn clause_items(&mut self, min_broken: usize, sep: Sep, item: impl Fn(&mut Self) -> R) -> R<usize> {
        let comment = self.line_comment_behind_previous();
        let g = self.open_bare();
        self.push(Cmd::Indent);
        self.line();
        let n = self.styled_list(sep, item)?;
        self.block_end();
        self.push(Cmd::Dedent);
        self.close(g, comment || n >= min_broken);
        Ok(n)
    }

    /// `min_broken` for `name = value` and `name AS definition`.
    fn set_min(&self) -> usize {
        if self.opts.break_set {
            1
        } else {
            2
        }
    }

    /// `min_broken` for `GROUP BY` and `ORDER BY`.
    fn group_min(&self) -> usize {
        if self.opts.break_group_by {
            1
        } else {
            usize::MAX
        }
    }

    /// `min_broken` for `VALUES`.
    fn values_min(&self, inline: bool) -> usize {
        if self.opts.break_values && !inline {
            1
        } else {
            usize::MAX
        }
    }

    /// `KW condition` of `WHERE` or `HAVING`, with every operand of a chain on its own line.
    fn condition_clause(&mut self, kw: Kw) -> R<bool> {
        self.unit(|p| p.condition_clause_inner(kw))
    }

    fn condition_clause_inner(&mut self, kw: Kw) -> R<bool> {
        let inline = std::mem::take(&mut self.inline);
        self.expect(kw)?;
        let indent = self.push(Cmd::Nop);
        let brk = self.push(Cmd::Space);
        let own = self.own_comment() || self.line_comment_behind_previous();
        let chain = self.condition()?;
        let force = chain.is_some() && self.opts.break_conditions;
        let must = own || force || self.block_comments();
        if force {
            self.force(chain);
        }
        if self.opts.break_where || must {
            self.cmds[indent] = Cmd::Indent;
            self.cmds[brk] = if inline && !must { Cmd::Line } else { Cmd::Hard };
            self.block_end();
            self.push(Cmd::Dedent);
        } else {
            self.indent(chain);
        }
        Ok(must || self.opts.break_where && !inline)
    }

    fn force(&mut self, chain: Option<Chain>) {
        if let Some(c) = chain {
            if let Cmd::Group { force, .. } = &mut self.cmds[c.group] {
                *force = true;
            }
        }
    }

    fn indent(&mut self, chain: Option<Chain>) {
        if let Some(c) = chain {
            self.cmds[c.indent] = Cmd::Indent;
            self.cmds[c.dedent] = Cmd::Dedent;
        }
    }

    // ---- expressions ----

    /// An expression whose `AND`/`OR` lines are indented if they are broken.
    fn expr_in(&mut self) -> R {
        let chain = self.expr()?;
        self.indent(chain);
        Ok(())
    }

    fn sp_expr(&mut self) -> R {
        self.sp();
        self.expr_in()
    }

    fn expr(&mut self) -> R<Option<Chain>> {
        self.deeper(Self::or_expr)
    }

    fn or_expr(&mut self) -> R<Option<Chain>> {
        let styled = std::mem::take(&mut self.styled);
        self.chain(OR, styled, |p| p.chain(AND, styled, |p| p.not_expr().map(|_| None)))
    }

    /// If `styled` is set, every operand is between two `Nop`s, see `arrange`.
    fn chain(&mut self, kw: Kw, styled: bool, operand: impl Fn(&mut Self) -> R<Option<Chain>>) -> R<Option<Chain>> {
        let t = self.cur();
        if t.lead.0 != t.lead.1 {
            self.write_lead(t.lead);
        }
        let group = self.push(Cmd::Nop);
        let mark = |p: &mut Self| {
            if styled {
                p.push(Cmd::Nop);
            }
        };
        mark(self);
        let first = operand(self)?;
        if !self.is(kw) {
            return Ok(first);
        }
        mark(self);
        self.indent(first);
        let indent = self.push(Cmd::Nop);
        while self.is(kw) {
            self.line();
            mark(self);
            // Only the next condition, even if it is part of a chain.
            self.condition = self.claim();
            self.key();
            self.sp();
            let c = operand(self)?;
            self.indent(c);
            mark(self);
        }
        let dedent = self.push(Cmd::Nop);
        self.close(group, false);
        Ok(Some(Chain { group, indent, dedent }))
    }

    /// An expression that is a condition: a comment above it can set the layout of its
    /// `AND` or `OR` chain, like that of a list.
    fn condition(&mut self) -> R<Option<Chain>> {
        match self.list_style() {
            None => self.expr(),
            Some((comment, style)) => self.styled_condition(comment, style),
        }
    }

    #[inline(never)]
    fn styled_condition(&mut self, comment: u32, style: ListStyle) -> R<Option<Chain>> {
        self.write_lead((self.cur().lead.0, comment + 1));
        let from = self.cmds.len();
        self.styled = true;
        let chain = self.expr()?;
        if style == ListStyle::Keep {
            let group = from;
            self.cmds.truncate(from);
            self.open_bare();
            let indent = self.push(Cmd::Nop);
            self.push_source(comment);
            let dedent = self.push(Cmd::Nop);
            self.close(group, false);
            return Ok(Some(Chain { group, indent, dedent }));
        }
        if let Some(chain) = chain {
            self.force(Some(chain));
            match style {
                ListStyle::Fill => self.arrange(chain, usize::MAX),
                ListStyle::Columns(n) if n > 1 => self.arrange(chain, n),
                _ => {}
            }
        }
        Ok(chain)
    }

    /// Puts `columns` aligned operands of a chain on every line, or as many as fit.
    fn arrange(&mut self, chain: Chain, columns: usize) {
        let mut breaks = Vec::new();
        let mut i = chain.indent + 1;
        while i < chain.dedent {
            match self.cmds[i] {
                Cmd::Group { end, .. } => i = end as usize,
                Cmd::Line => breaks.push(i),
                _ => {}
            }
            i += 1;
        }
        if columns == usize::MAX {
            breaks.into_iter().for_each(|i| self.cmds[i] = Cmd::Pack);
            return;
        }
        // Start and end of the operands, which are `Nop`s.
        let mut start = chain.group + 1;
        let mut operands = Vec::new();
        for i in &breaks {
            let end = if operands.is_empty() { chain.indent } else { *i };
            operands.push((start, end - 1));
            start = i + 1;
        }
        operands.push((start, chain.dedent - 1));
        // Column and number of the operands that others follow on the same line.
        let mut cells = Vec::new();
        let mut column = 0;
        for (n, i) in breaks.iter().enumerate() {
            // Comments in front of the next operand or behind this one end the line.
            let next = self.cmds[operands[n + 1].0 + 1..].iter().find(|c| !matches!(c, Cmd::Nop));
            let trail = self.cmds[operands[n].0..operands[n].1].iter().any(|c| matches!(c, Cmd::Trail(_)));
            if trail || matches!(next, Some(Cmd::Own(_))) || column + 1 == columns {
                self.cmds[*i] = Cmd::Hard;
                column = 0;
            } else {
                self.cmds[*i] = Cmd::Pad(1);
                cells.push((column, n));
                column += 1;
            }
        }
        let src = Source { text: self.text, tokens: self.tokens, comments: self.comments };
        let width = |c: &(usize, usize)| flat_width(&self.cmds[operands[c.1].0..operands[c.1].1], &src);
        // Nothing is aligned if an operand needs several lines.
        if let Some(widths) = cells.iter().map(width).collect::<Option<Vec<u32>>>() {
            let mut max = vec![0; columns.min(operands.len())];
            for (cell, w) in cells.iter().zip(&widths) {
                max[cell.0] = max[cell.0].max(*w);
            }
            for (cell, w) in cells.iter().zip(&widths) {
                self.cmds[breaks[cell.1]] = Cmd::Pad(max[cell.0] - w + 1);
            }
        }
        for (start, end) in operands {
            self.cmds[start] = Cmd::Item { end: end as u32 };
            self.cmds[end] = Cmd::GroupEnd;
        }
    }

    /// The condition behind a keyword at the start of a group. If the group is broken, a
    /// chain goes below the keyword, like in `WHERE`. Returns whether there is one.
    fn condition_below(&mut self) -> R<bool> {
        let indent = self.push(Cmd::Nop);
        let brk = self.push(Cmd::Space);
        let styled = self.list_style().is_some();
        let chain = self.condition()?;
        let below = chain.is_some();
        let Some(c) = chain.filter(|_| self.opts.break_when || styled) else {
            self.indent(chain);
            return Ok(below);
        };
        // The chain breaks together with the group.
        let end = self.cmds.len() - 1;
        self.cmds[c.group] = Cmd::Nop;
        self.cmds[end] = Cmd::Nop;
        self.cmds[indent] = Cmd::Indent;
        self.cmds[brk] = Cmd::Line;
        self.push(Cmd::Dedent);
        Ok(true)
    }

    /// `KW condition THEN`. `THEN` or the like stays at the end of the condition, but goes
    /// below `KW` if the parts of the condition are on several lines.
    fn control_condition(&mut self, then: Kw) -> R {
        let g = self.open();
        self.key();
        let several = self.condition_below()?;
        self.then(several, then)?;
        self.close(g, false);
        Ok(())
    }

    fn then(&mut self, several: bool, then: Kw) -> R {
        if several {
            self.line();
        } else {
            self.sp();
        }
        self.expect(then)
    }

    fn not_expr(&mut self) -> R {
        let unit = self.condition.take().or_else(|| self.claim());
        self.not_expr_inner()?;
        self.keep(unit);
        Ok(())
    }

    fn not_expr_inner(&mut self) -> R {
        while self.is(NOT) {
            self.key();
            self.sp();
        }
        if !self.predicate_ahead() {
            self.value_expr()?;
        }
        while self.predicate_ahead() {
            self.predicate()?;
        }
        Ok(())
    }

    fn comparison_ahead(&self) -> bool {
        self.cur().kind == Kind::Op
            && matches!(self.token_text(self.cur()), b"=" | b"<>" | b"!=" | b"<" | b"<=" | b">" | b">=")
    }

    fn predicate_ahead(&self) -> bool {
        match self.kw() {
            NO_KW => self.comparison_ahead(),
            BETWEEN | IN | LIKE | IS | OVERLAPS => true,
            NOT => self.any_at(1, &[BETWEEN, IN, LIKE]),
            MATCH => {
                !self.nearest && (self.op_at(1, "(") || self.any_at(1, &[UNIQUE, SIMPLE, PARTIAL, FULL]))
            }
            _ => false,
        }
    }

    /// `BETWEEN a AND b` goes to the next line if it does not fit, and `AND` to another
    /// one if that is not enough.
    fn between(&mut self) -> R {
        let all = self.open_bare();
        self.push(Cmd::Indent);
        self.line();
        let bounds = self.open_bare();
        if self.is(NOT) {
            self.key();
            self.sp();
        }
        self.key();
        self.opt_any(&[ASYMMETRIC, SYMMETRIC]);
        self.sp();
        self.value_expr()?;
        self.line();
        self.expect(AND)?;
        self.sp();
        self.value_expr()?;
        self.close(bounds, false);
        self.push(Cmd::Dedent);
        self.close(all, false);
        Ok(())
    }

    fn predicate(&mut self) -> R {
        if self.is(BETWEEN) || self.is(NOT) && self.is_at(1, BETWEEN) {
            return self.between();
        }
        if self.is(IN) && self.op_at(1, "(") || self.is(NOT) && self.is_at(1, IN) && self.op_at(2, "(") {
            // What does not fit is broken inside of the parentheses, like all lists.
            self.opt(&[NOT]);
            self.sp_keys(&[IN])?;
            self.sp();
            if self.is_query(0) {
                return self.value_expr();
            }
            return self.expr_list_in_parens();
        }
        let w = self.wrap();
        if self.comparison_ahead() {
            let sub = self.opts.standard_operators && self.op("!=");
            self.tok_as(Case::Preserve, if sub { Sub::NotEqual } else { Sub::No });
            self.sp();
            if self.any(&[ALL, SOME, ANY]) && self.op_at(1, "(") {
                self.key();
                self.sp();
                self.operand_in_parens()?;
            } else {
                self.value_expr()?;
            }
            self.unwrap(w);
            return Ok(());
        }
        if self.is(NOT) {
            self.key();
            self.sp();
        }
        let kw = self.kw();
        self.key();
        match kw {
            IN => {
                // `position('a' IN x)` or a template.
                self.sp();
                self.value_expr()?;
            }
            LIKE => {
                self.sp();
                self.value_expr()?;
                if self.opt(&[ESCAPE]) {
                    self.sp();
                    self.value_expr()?;
                }
            }
            IS => {
                self.opt(&[NOT]);
                if self.opt(&[DISTINCT, FROM]) {
                    self.sp();
                    self.value_expr()?;
                } else if !self.opt_any(&[NULL, TRUE, FALSE, UNKNOWN]) {
                    return Err("NULL");
                }
            }
            MATCH => {
                self.opt(&[UNIQUE]);
                self.opt_any(&[SIMPLE, PARTIAL, FULL]);
                self.sp();
                self.operand_in_parens()?;
            }
            _ => {
                self.sp();
                self.value_expr()?;
            }
        }
        self.unwrap(w);
        Ok(())
    }

    fn operand_in_parens(&mut self) -> R {
        if self.is_query(0) {
            self.query_in_parens(false)
        } else {
            self.expr_list_in_parens()
        }
    }

    fn value_expr(&mut self) -> R {
        self.operators(&["+", "-", "||"], |p| p.operators(&["*", "/", "%"], Self::operand))
    }

    /// `operand (operator operand)*`
    fn operators(&mut self, operators: &[&str], operand: impl Fn(&mut Self) -> R) -> R {
        operand(self)?;
        if !self.operator(operators) {
            return Ok(());
        }
        let chain = self.push(Cmd::Nop);
        while self.operator(operators) {
            let w = self.wrap();
            self.raw();
            self.sp();
            operand(self)?;
            self.unwrap(w);
        }
        self.cmds[chain] = Cmd::Chain { end: self.cmds.len() as u32 - 1 };
        Ok(())
    }

    fn operator(&self, operators: &[&str]) -> bool {
        self.cur().kind == Kind::Op && operators.iter().any(|o| self.op(o))
    }

    fn operand(&mut self) -> R {
        self.unary()?;
        loop {
            if self.is(AT) && self.is_at(1, TIME) && self.is_at(2, ZONE) {
                let w = self.wrap();
                self.key();
                self.sp_keys(&[TIME, ZONE])?;
                self.sp();
                self.unary()?;
                self.unwrap(w);
            } else if !self.opt(&[AT, LOCAL]) {
                return Ok(());
            }
        }
    }

    fn unary(&mut self) -> R {
        while self.op("-") || self.op("+") {
            let minus = self.op("-");
            self.raw();
            // `--` would start a comment.
            if minus && self.op("-") {
                self.sp();
            }
        }
        self.primary()?;
        self.postfix()
    }

    fn postfix(&mut self) -> R {
        loop {
            if self.cur().kind != Kind::Op {
                return Ok(());
            }
            match self.token_text(self.cur()) {
                b"." => {
                    self.raw();
                    match self.cur().kind {
                        Kind::Word | Kind::Quoted => {
                            if self.op_at(1, "(") {
                                self.tok(self.opts.function_case);
                                self.arguments(NO_KW)?;
                                self.call_suffix()?;
                            } else {
                                self.raw();
                            }
                        }
                        Kind::Str => self.string()?,
                        _ => self.expect_op("*")?,
                    }
                }
                b"[" => {
                    if self.op_at(1, "*") && self.op_at(2, "]") {
                        self.raw();
                        self.raw();
                        self.raw();
                    } else {
                        self.brackets("[", "]", false, |p| p.expr_in().map(|_| false))?;
                    }
                }
                b"::" => {
                    self.raw();
                    self.raw();
                    if self.op("(") {
                        self.arguments(NO_KW)?;
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn expr_list_in_parens(&mut self) -> R {
        self.list_in_brackets("(", ")", self.list_sep(), Self::expr_in)
    }

    /// For lists of values and columns.
    fn list_sep(&self) -> Sep {
        if self.opts.break_lists {
            Sep::Line
        } else {
            Sep::Pack
        }
    }

    /// Rows like `(1, 2)` that do not fit get a line per item, or are packed if they
    /// consist of plain literals and `break_lists` is off.
    fn literal_sep(&self) -> Sep {
        if self.opts.break_lists {
            return Sep::Line;
        }
        let close = self.cur().pair as usize;
        let literal = |t: &Token| {
            matches!(t.kind, Kind::Number | Kind::Str)
                || t.kind == Kind::Op && matches!(self.token_text(t), b"," | b"-")
                || t.kw == NULL
        };
        let items = close > self.pos && self.tokens[self.pos + 1..close].iter().all(literal);
        if items {
            Sep::Pack
        } else {
            Sep::Line
        }
    }

    fn primary(&mut self) -> R {
        let t = self.cur();
        match t.kind {
            Kind::Number | Kind::Binary => {
                self.raw();
                return Ok(());
            }
            Kind::Str => return self.string(),
            Kind::Op => return self.primary_op(),
            Kind::Quoted | Kind::Word => {}
            Kind::Dollar | Kind::Bad | Kind::Eof => return Err("expression"),
        }
        let next = self.at(1);
        let paren = self.is_op(next, "(");
        match t.kw {
            NO_KW => {}
            NULL | TRUE | FALSE | CURRENT_DATE | CURRENT_USER | CURRENT_CATALOG | CURRENT_SCHEMA | CURRENT_PATH => {
                self.key();
                return Ok(());
            }
            CURRENT_TIME | CURRENT_TIMESTAMP | LOCALTIME | LOCALTIMESTAMP => {
                self.key();
                if paren {
                    self.expr_list_in_parens()?;
                }
                return Ok(());
            }
            CASE => return self.case_expr(),
            CAST | TRY_CAST if paren => {
                self.tok(self.opts.function_case);
                return self.parens(false, |p| {
                    p.expr_in()?;
                    let w = p.wrap();
                    p.expect(AS)?;
                    p.sp();
                    p.data_type()?;
                    p.unwrap(w);
                    if let Cmd::Wrap { alias, .. } = &mut p.cmds[w] {
                        *alias = p.opts.break_alias;
                    }
                    Ok(false)
                });
            }
            EXISTS | UNIQUE if paren && self.is_query_in(1, true) => {
                self.key();
                self.sp();
                return self.query_in_parens(false);
            }
            // Without a field it is a type constructor like `DATE '..'`.
            INTERVAL if next.kind == Kind::Str
                && (self.is_at(2, UESCAPE) || self.any_at(2, &[YEAR, MONTH, DAY, HOUR, MINUTE, SECOND]))
                || (self.is_op(next, "-") || self.is_op(next, "+")) && self.at(2).kind == Kind::Str =>
            {
                self.key();
                self.sp();
                if self.cur().kind == Kind::Op {
                    self.raw();
                }
                self.string()?;
                self.sp();
                return self.interval_qualifier();
            }
            DOUBLE if next.kw == PRECISION && self.at(2).kind == Kind::Str => {
                self.double_precision();
                return self.sp_string();
            }
            ARRAY if self.is_op(next, "[") => {
                self.key();
                return self.array();
            }
            ROW if paren => {
                self.key();
                return self.list_in_brackets("(", ")", Sep::Line, Self::aliased_expr);
            }
            GROUPING if paren => {
                self.tok(self.opts.function_case);
                return self.expr_list_in_parens();
            }
            RUNNING | FINAL if matches!(next.kind, Kind::Word | Kind::Quoted) && self.op_at(2, "(") => {
                self.key();
                self.sp();
            }
            _ => {}
        }
        let t = self.cur();
        // `DATE '2024-01-01'`
        if self.at(1).kind == Kind::Str && t.kind == Kind::Word && !is_reserved(t.kw) && !self.is_template() {
            self.type_word();
            return self.sp_string();
        }
        if self.op_at(1, "->") {
            self.name()?;
            return self.lambda_body();
        }
        // Possibly qualified function name.
        let mut n = 1;
        while self.op_at(n, ".") && matches!(self.at(n + 1).kind, Kind::Word | Kind::Quoted) {
            n += 2;
        }
        if self.op_at(n, "(") {
            let special = matches!(
                t.kw,
                LISTAGG | TRIM | NORMALIZE | EXTRACT | LEFT | RIGHT | JSON_ARRAY | JSON_EXISTS | JSON_OBJECT | JSON_QUERY
                    | JSON_SERIALIZE | JSON_VALUE
            );
            if is_reserved(t.kw) && !special {
                return Err("expression");
            }
            let function = if n == 1 { t.kw } else { NO_KW };
            for _ in 1..n {
                self.raw();
            }
            self.tok(self.opts.function_case);
            self.arguments(function)?;
            return self.call_suffix();
        }
        if !self.name_at(0) {
            return Err("expression");
        }
        self.raw();
        if self.is(OVER) && (self.op_at(1, "(") || self.name_at(1)) {
            return self.call_suffix();
        }
        Ok(())
    }

    fn primary_op(&mut self) -> R {
        match self.token_text(self.cur()) {
            b"?" | b"*" => {
                self.raw();
                Ok(())
            }
            // `:name`, a parameter of DBeaver and other clients.
            b":" if matches!(self.at(1).kind, Kind::Word | Kind::Quoted | Kind::Number) => {
                self.raw();
                self.raw();
                Ok(())
            }
            b"[" => self.array(),
            b"(" => {
                let close = self.cur().pair as usize;
                if close == 0 {
                    return Err(")");
                }
                if self.tokens.get(close + 1).is_some_and(|t| self.is_op(t, "->")) {
                    self.names()?;
                    return self.lambda_body();
                }
                if self.is_query(0) {
                    self.query_in_parens(false)?;
                } else {
                    let sep = self.literal_sep();
                    // The line break behind the parenthesis if there is a chain only.
                    let mut soft = None;
                    self.parens(false, |p| {
                        let first = p.cmds.len() - 1;
                        let styled = p.list_style().is_some();
                        if styled && p.comma_before(close) {
                            return p.styled_list(sep, Self::expr_in).map(|_| false);
                        }
                        let chain = p.condition()?;
                        if p.op(",") {
                            p.indent(chain);
                            p.comma(sep);
                            p.list(sep, Self::expr_in)?;
                        } else if let Some(c) = chain {
                            soft = Some(first).filter(|_| !styled);
                            // The chain breaks together with the parentheses.
                            let end = p.cmds.len() - 1;
                            p.cmds[c.group] = Cmd::Nop;
                            p.cmds[end] = Cmd::Nop;
                        }
                        Ok(false)
                    })?;
                    if let Some(soft) = soft.filter(|_| !self.opts.break_parentheses) {
                        self.cmds[soft] = Cmd::Nop;
                        if let Some(n) = self.cmds.iter().rposition(|c| *c == Cmd::Soft) {
                            self.cmds[n] = Cmd::Nop;
                        }
                    }
                }
                // `(a - b) DAY TO SECOND`
                if self.any(&[YEAR, MONTH, DAY, HOUR, MINUTE, SECOND]) && (self.is_at(1, TO) || self.op_at(1, "(")) {
                    self.sp();
                    self.interval_qualifier()?;
                } else if self.any(&[YEAR, MONTH, DAY, HOUR, MINUTE, SECOND])
                    && (self.is_at(1, AS) || self.at(1).kind == Kind::Op && !self.op_at(1, ",") && !self.op_at(1, ";"))
                {
                    // Could be an alias as well (`ROW((a) day)`), so the case stays.
                    self.sp();
                    self.raw();
                }
                Ok(())
            }
            _ => Err("expression"),
        }
    }

    fn lambda_body(&mut self) -> R {
        self.sp();
        self.expect_op("->")?;
        self.sp_expr()
    }

    fn array(&mut self) -> R {
        self.list_in_brackets("[", "]", self.list_sep(), Self::expr_in)
    }

    fn interval_qualifier(&mut self) -> R {
        loop {
            if !self.any(&[YEAR, MONTH, DAY, HOUR, MINUTE, SECOND]) {
                return Err("interval field");
            }
            self.key();
            if self.op("(") {
                self.parens(false, |p| p.list(Sep::Line, Self::type_parameter).map(|_| false))?;
            }
            if !self.opt(&[TO]) {
                return Ok(());
            }
            self.sp();
        }
    }

    /// What belongs to the group closed just before, on the same line or on the next one.
    fn follow(&mut self, indent: bool, after: After, case: usize, f: impl FnOnce(&mut Self) -> R) -> R {
        let start = self.push(Cmd::Nop);
        f(self)?;
        let end = self.push(Cmd::WrapEnd) as u32;
        self.cmds[start] = Cmd::Follow { end, indent, after, case: case as u32 };
        Ok(())
    }

    /// `ELSE value` or `RETURN value`, with the value indented below if it does not fit.
    fn key_with_value(&mut self, after: After, case: usize) -> R {
        let word = self.open();
        self.key();
        self.close(word, false);
        self.follow(true, after, case, |p| p.expr().map(|_| ()))
    }

    fn case_expr(&mut self) -> R {
        let g = self.open();
        self.expect(CASE)?;
        if !self.is(WHEN) {
            self.sp_expr()?;
        }
        self.push(Cmd::Indent);
        let trailing = self.opts.then_style == ThenStyle::Trailing;
        let mut n = 0;
        while self.is(WHEN) {
            n += 1;
            self.line();
            let unit = self.claim();
            let when = self.open();
            self.key();
            let several = self.condition_below()?;
            if trailing {
                self.then(several, THEN)?;
                self.close(when, false);
                self.follow(true, After::Then, g, |p| p.expr().map(|_| ()))?;
            } else {
                self.close(when, false);
                self.follow(self.opts.then_style == ThenStyle::Indented, After::Condition, g, |p| {
                    p.expect(THEN)?;
                    p.sp_expr()
                })?;
            }
            self.keep(unit);
        }
        if n == 0 {
            return Err("WHEN");
        }
        if self.is(ELSE) {
            self.line();
            let unit = self.claim();
            if trailing {
                self.key_with_value(After::Else, g)?;
            } else {
                self.key();
                self.sp_expr()?;
            }
            self.keep(unit);
        }
        self.block_end();
        self.push(Cmd::Dedent);
        self.line();
        self.expect(END)?;
        self.close(g, self.opts.break_case || n > 1);
        Ok(())
    }

    // ---- function calls ----

    fn arguments(&mut self, function: Kw) -> R {
        let json = matches!(
            function,
            JSON | JSON_ARRAY | JSON_EXISTS | JSON_OBJECT | JSON_QUERY | JSON_SERIALIZE | JSON_VALUE
        );
        // Literals are packed in long lists only; two or three arguments never need it.
        self.parens(false, |p| {
            let first = p.pos;
            let quantifier =
                p.any(&[DISTINCT, ALL]) && !p.op_at(1, ",") && !p.op_at(1, ")") && !p.op_at(1, ".");
            if p.is(ORDER) {
                p.order_by()?;
                return Ok(false);
            }
            // Simple arguments stay together on a line of their own if they fit.
            let together = p.open_bare();
            p.styled_list(Sep::Line, |p| {
                if quantifier && p.pos == first {
                    p.key();
                    p.sp();
                }
                p.argument(function, json)
            })?;
            if json || p.opts.break_arguments || p.has_nested_call(together) {
                p.cmds[together] = Cmd::Nop;
            } else {
                p.close(together, false);
            }
            if p.is(ORDER) {
                p.line();
                p.order_by()?;
            }
            if p.is(COPARTITION) {
                p.line();
                p.key();
                p.sp();
                p.list(Sep::Pack, |p| {
                    p.parens(false, |p| p.list(Sep::Line, Self::qualified_name).map(|_| false))
                })?;
            }
            Ok(false)
        })
    }

    /// Is there a call with arguments, something else in parentheses or a named argument
    /// behind command `from`? Then a line of all arguments would be hard to read.
    fn has_nested_call(&self, from: usize) -> bool {
        self.cmds[from..].iter().any(|c| match *c {
            Cmd::Tok(k, _) => {
                let k = k as usize;
                let t = &self.tokens[k];
                self.is_op(t, "=>") || self.is_op(t, "(") && !self.is_op(&self.tokens[k + 1], ")")
            }
            _ => false,
        })
    }

    fn argument(&mut self, function: Kw, json: bool) -> R {
        if self.name_at(0) && self.op_at(1, "=>") {
            self.name()?;
            self.sp();
            self.raw();
            self.sp();
        }
        if self.is(TABLE) && self.op_at(1, "(") {
            return self.table_argument();
        }
        if self.is(DESCRIPTOR) && self.op_at(1, "(") {
            self.key();
            return self.parens(false, |p| {
                p.list(Sep::Line, |p| {
                    p.name()?;
                    if !p.op(",") && !p.op(")") {
                        p.sp();
                        p.data_type()?;
                    }
                    Ok(())
                })
                .map(|_| false)
            });
        }
        if json {
            return self.json_argument(function);
        }
        match function {
            EXTRACT if self.is_at(1, FROM) => self.key(),
            NORMALIZE if self.any(&[NFC, NFD, NFKC, NFKD]) && self.op_at(1, ")") => self.key(),
            TRIM if self.any(&[LEADING, TRAILING, BOTH]) && !self.op_at(1, ")") && !self.op_at(1, ",") => {
                self.key();
                if !self.is(FROM) {
                    self.sp_expr()?;
                }
            }
            TRIM if self.is(FROM) => {
                self.key();
                self.sp();
                return self.expr_in();
            }
            _ => self.expr_in()?,
        }
        // `substring(a FROM 1 FOR 2)`, `overlay(a PLACING b FROM 1)`
        while self.any(&[FROM, FOR, PLACING]) {
            let w = self.wrap();
            self.key();
            self.sp_expr()?;
            self.unwrap(w);
        }
        if self.is(ON) && self.is_at(1, OVERFLOW) {
            self.line();
            self.key();
            self.sp_keys(&[OVERFLOW])?;
            if !self.opt(&[ERROR]) {
                self.sp_keys(&[TRUNCATE])?;
                if self.cur().kind == Kind::Str {
                    self.sp_string()?;
                }
                if self.opt_any(&[WITH, WITHOUT]) {
                    self.sp_keys(&[COUNT])?;
                }
            }
        }
        Ok(())
    }

    fn json_argument(&mut self, function: Kw) -> R {
        if !self.is(RETURNING) {
            if function == JSON_OBJECT
                && self.is(KEY)
                && !self.op_at(1, ":")
                && !self.op_at(1, ".")
                && !self.op_at(1, "(")
                && !self.is_at(1, VALUE)
            {
                self.key();
                self.sp();
            }
            self.expr_in()?;
        }
        if function == JSON_OBJECT {
            if self.op(":") {
                self.raw();
                self.sp_expr()?;
            } else if self.opt(&[VALUE]) {
                self.sp_expr()?;
            }
        }
        self.json_options()
    }

    /// Everything that may follow an argument of a JSON function.
    fn json_options(&mut self) -> R {
        loop {
            match self.kw() {
                FORMAT => {
                    self.sp_keys(&[FORMAT, JSON])?;
                    if self.opt(&[ENCODING]) && !self.opt_any(&[UTF8, UTF16, UTF32]) {
                        return Err("UTF8");
                    }
                }
                AS => {
                    self.sp_keys(&[AS])?;
                    self.sp_name()?;
                }
                PASSING => {
                    self.line();
                    self.key();
                    self.clause_items(usize::MAX, Sep::Line, |p| {
                        p.expr_in()?;
                        if p.is(FORMAT) {
                            p.sp_keys(&[FORMAT, JSON])?;
                            p.opt(&[ENCODING]);
                            p.opt_any(&[UTF8, UTF16, UTF32]);
                        }
                        p.sp_keys(&[AS])?;
                        p.sp_name()
                    })?;
                }
                RETURNING => {
                    // First in the parentheses if there are no arguments.
                    if !self.is_op(&self.tokens[self.pos - 1], "(") {
                        self.line();
                    }
                    self.key();
                    self.sp();
                    self.data_type()?;
                }
                WITH | WITHOUT => {
                    self.line();
                    self.key();
                    if self.opt(&[UNIQUE]) {
                        self.opt(&[KEYS]);
                    } else {
                        self.opt_any(&[CONDITIONAL, UNCONDITIONAL]);
                        self.opt(&[ARRAY]);
                        self.sp_keys(&[WRAPPER])?;
                    }
                }
                KEEP | OMIT => {
                    self.line();
                    self.key();
                    self.sp_keys(&[QUOTES])?;
                    self.opt(&[ON, SCALAR, TEXT_STRING]);
                }
                DEFAULT => {
                    self.line();
                    self.key();
                    self.sp_expr()?;
                }
                ERROR | NULL | EMPTY | ABSENT | TRUE | FALSE | UNKNOWN => {
                    self.line();
                    self.key();
                    self.opt_any(&[ARRAY, OBJECT]);
                }
                ON => {
                    self.sp_keys(&[ON])?;
                    if !self.opt_any(&[EMPTY, ERROR, NULL]) {
                        return Err("ERROR");
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn table_argument(&mut self) -> R {
        self.expect(TABLE)?;
        if self.is_query(0) {
            self.query_in_parens(false)?;
        } else {
            self.parens(false, |p| p.qualified_name().map(|_| false))?;
        }
        if self.is(AS) || self.name_at(0) && !self.any(&[PARTITION, PRUNE, KEEP, COPARTITION]) {
            self.alias()?;
        }
        self.push(Cmd::Indent);
        if self.is(PARTITION) {
            self.line();
            self.key();
            self.sp_keys(&[BY])?;
            self.sp_expr()?;
        }
        if self.any(&[PRUNE, KEEP]) {
            self.line();
            self.key();
            self.sp_keys(&[WHEN, EMPTY])?;
        }
        if self.is(ORDER) {
            self.line();
            self.key();
            self.sp_keys(&[BY])?;
            self.sp();
            if self.op("(") {
                self.parens(false, |p| p.list(Sep::Line, Self::sort_item).map(|_| false))?;
            } else {
                self.sort_item()?;
            }
        }
        self.push(Cmd::Dedent);
        Ok(())
    }

    /// `WITHIN GROUP`, `FILTER`, `IGNORE NULLS` and `OVER`.
    fn call_suffix(&mut self) -> R {
        if self.is(WITHIN) && self.is_at(1, GROUP) {
            self.sp_keys(&[WITHIN, GROUP])?;
            self.sp();
            self.parens(false, |p| p.order_by().map(|_| false))?;
        }
        if self.is(FILTER) && self.op_at(1, "(") {
            self.sp_keys(&[FILTER])?;
            self.sp();
            self.parens(false, |p| {
                let g = p.open();
                p.expect(WHERE)?;
                p.condition_below()?;
                p.close(g, false);
                Ok(false)
            })?;
        }
        if self.any(&[IGNORE, RESPECT]) && self.is_at(1, NULLS) {
            self.sp();
            self.key();
            self.sp_keys(&[NULLS])?;
        }
        if self.is(OVER) && (self.op_at(1, "(") || self.name_at(1)) {
            self.sp_keys(&[OVER])?;
            self.sp();
            if self.op("(") {
                self.window_specification()?;
            } else {
                self.name()?;
            }
        }
        Ok(())
    }

    fn window_specification(&mut self) -> R {
        self.parens(false, |p| {
            let mut first = true;
            let mut next = |p: &mut Self| {
                if !std::mem::take(&mut first) {
                    p.line();
                }
            };
            let clause = [PARTITION, ORDER, MEASURES, RANGE, ROWS, GROUPS];
            // Without a frame, all of it stays together on a line of its own if it fits.
            let together = p.open_bare();
            if p.name_at(0) && (p.op_at(1, ")") || p.any_at(1, &clause)) {
                next(p);
                p.name()?;
            }
            if p.is(PARTITION) {
                next(p);
                p.partition_by()?;
            }
            if p.is(ORDER) {
                next(p);
                p.order_by()?;
            }
            let mut force = false;
            if p.op(")") && !p.opts.break_arguments {
                p.close(together, false);
                return Ok(false);
            }
            p.cmds[together] = Cmd::Nop;
            if p.is(MEASURES) {
                next(p);
                p.measures()?;
                force = true;
            }
            if p.any(&[RANGE, ROWS, GROUPS]) {
                next(p);
                p.key();
                p.sp();
                if p.is(BETWEEN) {
                    p.key();
                    p.sp();
                    p.frame_bound()?;
                    p.sp_keys(&[AND])?;
                    p.sp();
                }
                p.frame_bound()?;
                if p.opt(&[EXCLUDE])
                    && !(p.opt(&[CURRENT, ROW]) || p.opt(&[NO, OTHERS]) || p.opt_any(&[GROUP, TIES]))
                {
                    return Err("CURRENT ROW");
                }
            }
            Ok(p.pattern_clauses()? || force)
        })
    }

    fn frame_bound(&mut self) -> R {
        if self.is(CURRENT) && self.is_at(1, ROW) {
            self.key();
            return self.sp_keys(&[ROW]);
        }
        if self.is(UNBOUNDED) {
            self.key();
        } else {
            self.value_expr()?;
        }
        if !self.opt_any(&[PRECEDING, FOLLOWING]) {
            return Err("PRECEDING");
        }
        Ok(())
    }

    fn partition_by(&mut self) -> R {
        self.expect(PARTITION)?;
        self.sp_keys(&[BY])?;
        self.clause_items(usize::MAX, self.list_sep(), Self::expr_in)?;
        Ok(())
    }

    fn order_by(&mut self) -> R {
        self.order_by_items(usize::MAX)
    }

    fn order_by_items(&mut self, min_broken: usize) -> R {
        self.expect(ORDER)?;
        self.sp_keys(&[BY])?;
        self.clause_items(min_broken, self.list_sep(), Self::sort_item)?;
        Ok(())
    }

    fn sort_item(&mut self) -> R {
        self.expr_in()?;
        self.opt_any(&[ASC, DESC]);
        if self.opt(&[NULLS]) && !self.opt_any(&[FIRST, LAST]) {
            return Err("FIRST");
        }
        Ok(())
    }

    // ---- types ----

    /// A word of a type; `INT` becomes `INTEGER`, the only other name that Trino has
    /// (`TypeRegistry`).
    fn type_word(&mut self) {
        let int = self.opts.full_type_names
            && self.cur().kind == Kind::Word
            && self.token_text(self.cur()).eq_ignore_ascii_case(b"int")
            && !self.op_at(1, "(");
        self.tok_as(self.opts.type_case, if int { Sub::Integer } else { Sub::No });
    }

    /// `DOUBLE PRECISION`, which becomes `DOUBLE`.
    fn double_precision(&mut self) {
        self.type_word();
        let (from, to) = (self.tokens[self.pos - 1].trail, self.cur().lead);
        if self.opts.full_type_names && from.0 == from.1 && to.0 == to.1 {
            self.tok_as(Case::Preserve, Sub::Empty);
        } else {
            self.sp();
            self.type_word();
        }
    }

    /// `<type, type>` as `(type, type)`.
    fn type_arguments(&mut self) -> R {
        let g = self.open();
        self.tok_as(Case::Preserve, Sub::Open);
        self.push(Cmd::Indent);
        self.push(Cmd::Soft);
        self.list(Sep::Line, Self::data_type)?;
        self.block_end();
        self.push(Cmd::Dedent);
        self.push(Cmd::Soft);
        if !self.op(">") {
            return Err(">");
        }
        self.tok_as(Case::Preserve, Sub::Close);
        self.close(g, false);
        Ok(())
    }

    /// `(38, 0)` and the like are never broken, `(a INTEGER, b DATE)` is if it does not fit.
    fn type_parameters(&mut self) -> R {
        let end = self.cur().pair as usize;
        let inside = self.tokens.get(self.pos + 1..end).unwrap_or_default();
        let sizes = inside.iter().all(|t| t.kind == Kind::Number || self.is_op(t, ","));
        let comments = |t: &Token| t.lead.0 != t.lead.1 || t.trail.0 != t.trail.1;
        if inside.is_empty() || !sizes || inside.iter().any(comments) || comments(self.cur()) {
            return self.parens(false, |p| p.list(Sep::Line, Self::type_parameter).map(|_| false));
        }
        while self.pos <= end {
            let comma = self.op(",");
            self.raw();
            if comma {
                self.sp();
            }
        }
        Ok(())
    }

    fn type_parameter(&mut self) -> R {
        if self.cur().kind == Kind::Number {
            self.raw();
            return Ok(());
        }
        self.data_type()
    }

    fn data_type(&mut self) -> R {
        self.deeper(Self::data_type_inner)
    }

    fn data_type_inner(&mut self) -> R {
        let t = self.cur();
        if !self.name_at(0) {
            return Err("data type");
        }
        match t.kw {
            ROW if self.op_at(1, "(") => {
                self.type_word();
                self.parens(false, |p| p.list(Sep::Line, Self::row_field).map(|_| false))?;
            }
            INTERVAL if self.any_at(1, &[YEAR, MONTH, DAY, HOUR, MINUTE, SECOND]) => {
                self.type_word();
                self.sp();
                loop {
                    self.type_word();
                    if self.op("(") {
                        self.type_parameters()?;
                    }
                    if !self.is(TO) {
                        break;
                    }
                    self.sp();
                    self.type_word();
                    self.sp();
                }
            }
            DOUBLE if self.is_at(1, PRECISION) => self.double_precision(),
            TIMESTAMP | TIME => {
                self.type_word();
                if self.op("(") {
                    self.type_parameters()?;
                }
                if self.any(&[WITH, WITHOUT]) && self.is_at(1, TIME) {
                    for _ in 0..3 {
                        self.sp();
                        self.type_word();
                    }
                }
            }
            _ => {
                let generic = self.any(&[ARRAY, MAP]) && self.opts.full_type_names;
                self.type_word();
                if self.op("<") && generic {
                    self.type_arguments()?;
                } else if self.op("<") {
                    self.brackets("<", ">", false, |p| p.list(Sep::Line, Self::data_type).map(|_| false))?;
                } else if self.op("(") {
                    self.type_parameters()?;
                }
            }
        }
        while self.is(ARRAY) {
            self.sp();
            self.type_word();
            if self.op("[") {
                self.brackets("[", "]", false, |p| p.type_parameter().map(|_| false))?;
            }
        }
        Ok(())
    }

    /// `[name] type`
    fn row_field(&mut self) -> R {
        let next = self.at(1);
        let named = match next.kind {
            Kind::Quoted => true,
            Kind::Word => match next.kw {
                WITH | WITHOUT => false,
                PRECISION => !self.is(DOUBLE),
                ARRAY => self.op_at(2, "(") || self.op_at(2, "<"),
                YEAR | MONTH | DAY | HOUR | MINUTE | SECOND => !self.is(INTERVAL),
                kw => !is_reserved(kw),
            },
            _ => false,
        };
        if named {
            self.name()?;
            self.sp();
        }
        self.data_type()
    }

    // ---- queries ----

    /// Does the parenthesis `n` tokens ahead contain a query?
    fn is_query(&self, n: usize) -> bool {
        self.is_query_in(n, false)
    }

    /// The same, but `((SELECT 1))` also counts if `nested` is set, because nothing else than
    /// a query is possible here.
    fn is_query_in(&self, n: usize, nested: bool) -> bool {
        let mut i = self.pos + n;
        let mut outer = 0;
        // `((SELECT ..) UNION ..)`: look into the innermost parenthesis first.
        while self.tokens.get(i).is_some_and(|t| self.is_op(t, "(")) {
            i += 1;
            outer += 1;
        }
        if outer == 0 {
            return false;
        }
        let starts = match self.tokens[i].kw {
            SELECT | WITH | VALUES => true,
            TABLE => !self.is_op(&self.tokens[i + 1], "("),
            _ => false,
        };
        if !starts {
            return false;
        }
        for k in 1..outer {
            let close = self.tokens[i - k].pair as usize;
            if close == 0 {
                return false;
            }
            if nested && self.is_op(&self.tokens[close + 1], ")") {
                continue;
            }
            if !matches!(self.tokens[close + 1].kw, UNION | INTERSECT | EXCEPT | ORDER | LIMIT | OFFSET | FETCH) {
                return false;
            }
        }
        true
    }

    /// `(query)`; short queries stay on one line unless `force` is set.
    fn query_in_parens(&mut self, force: bool) -> R {
        self.parens(force, |p| {
            p.inline = !force && !p.opts.break_subqueries;
            let simple = p.query()?;
            p.inline = false;
            Ok(!simple)
        })
    }

    /// Returns whether the query is simple enough for a single line.
    fn query(&mut self) -> R<bool> {
        self.deeper(Self::query_inner)
    }

    fn query_inner(&mut self) -> R<bool> {
        // The query, or what is behind `WITH`.
        let unit = self.claim();
        let mut simple = true;
        while self.is(WITH) {
            simple = false;
            self.with_clause()?;
            let blank = self.had_blank(0);
            self.push(if blank { Cmd::Blank } else { Cmd::Hard });
        }
        let body = self.claim();
        simple &= self.query_primary()?;
        while self.any(&[UNION, INTERSECT, EXCEPT]) {
            simple = false;
            self.line();
            let set = self.claim();
            self.key();
            self.opt_any(&[ALL, DISTINCT]);
            if self.opt(&[CORRESPONDING]) && self.opt(&[BY]) {
                self.sp();
                self.names()?;
            }
            self.line();
            self.unit(Self::query_primary)?;
            self.keep(set);
        }
        if self.is(ORDER) {
            self.line();
            self.unit(|p| p.order_by_items(p.group_min()))?;
        }
        if self.is(OFFSET) {
            self.line();
            let unit = self.claim();
            self.key();
            self.sp();
            self.row_count()?;
            self.opt_any(&[ROW, ROWS]);
            self.keep(unit);
        }
        let mut limit = None;
        if self.is(LIMIT) {
            self.line();
            limit = self.claim();
            self.key();
            if !self.opt(&[ALL]) {
                self.sp();
                self.row_count()?;
            }
        } else if self.is(FETCH) {
            self.line();
            limit = self.claim();
            self.key();
            if !self.opt_any(&[FIRST, NEXT]) {
                return Err("FIRST");
            }
            if !self.any(&[ROW, ROWS]) {
                self.sp();
                self.row_count()?;
            }
            if !self.opt_any(&[ROW, ROWS]) {
                return Err("ROWS");
            }
            if !self.opt(&[ONLY]) {
                self.sp_keys(&[WITH, TIES])?;
            }
        }
        self.keep(limit);
        self.keep(body);
        self.keep(unit);
        Ok(simple)
    }

    fn row_count(&mut self) -> R {
        if self.cur().kind == Kind::Number || self.is_template() || self.op("?") || self.op(":") {
            return self.primary();
        }
        Err("row count")
    }

    fn with_clause(&mut self) -> R {
        self.expect(WITH)?;
        let cte = |p: &Self| p.is_at(1, AS) || p.op_at(1, "(");
        if self.is(SESSION) && !cte(self) {
            self.sp_keys(&[SESSION])?;
            self.clause_items(self.set_min(), Sep::Line, Self::assignment)?;
            return Ok(());
        }
        if self.is(FUNCTION) && !cte(self) {
            return self.with_items(Self::function_specification);
        }
        if self.is(RECURSIVE) {
            self.sp_keys(&[RECURSIVE])?;
        }
        self.with_items(|p| {
            p.name()?;
            if p.op("(") {
                p.sp();
                p.names()?;
            }
            p.sp_keys(&[AS])?;
            p.sp();
            p.query_in_parens(true)
        })
    }

    fn with_items(&mut self, item: impl Fn(&mut Self) -> R) -> R {
        if !self.opts.break_with {
            self.sp();
            self.list(Sep::Hard, item)?;
            return Ok(());
        }
        self.push(Cmd::Indent);
        self.push(Cmd::Hard);
        self.list(Sep::Hard, item)?;
        self.block_comments_end();
        self.push(Cmd::Dedent);
        Ok(())
    }

    fn query_primary(&mut self) -> R<bool> {
        match self.kw() {
            SELECT => self.select(),
            TABLE => {
                self.key();
                self.sp_qualified_name()?;
                Ok(true)
            }
            VALUES => {
                self.key();
                let inline = std::mem::take(&mut self.inline);
                self.clause_items(self.values_min(inline), Sep::Line, Self::expr_in)?;
                Ok(true)
            }
            _ if self.op("(") => {
                self.query_in_parens(false)?;
                Ok(false)
            }
            // A query that comes out of a template.
            _ if self.is_template() => {
                self.raw();
                Ok(true)
            }
            _ => Err("query"),
        }
    }

    fn select(&mut self) -> R<bool> {
        let inline = std::mem::take(&mut self.inline);
        self.expect(SELECT)?;
        if self.any(&[DISTINCT, ALL]) && !self.op_at(1, ",") && !self.op_at(1, ".") && !self.op_at(1, ";")
            && !self.is_at(1, FROM) && self.at(1).kind != Kind::Eof
        {
            self.sp();
            self.key();
        }
        let min_broken = if self.opts.break_select && !inline { 1 } else { 2 };
        let group = self.cmds.len();
        let mut simple = self.clause_items(min_broken, Sep::Line, Self::select_item)? == 1;
        if inline && self.opts.break_select && matches!(self.cmds[group], Cmd::Group { force: false, .. }) {
            let end = self.cmds.len() - 1;
            self.cmds[group] = Cmd::Nop;
            self.cmds[end] = Cmd::Nop;
        }
        if self.is(FROM) {
            self.line();
            self.inline = inline;
            simple &= self.unit(Self::from_clause)?;
        }
        if self.is(WHERE) {
            self.line();
            self.inline = inline;
            simple &= !self.condition_clause(WHERE)?;
        }
        if self.is(GROUP) {
            simple = false;
            self.line();
            self.unit(Self::group_by)?;
        }
        if self.is(HAVING) {
            simple = false;
            self.line();
            self.condition_clause(HAVING)?;
        }
        if self.is(WINDOW) {
            simple = false;
            self.line();
            self.key();
            self.clause_items(self.set_min(), Sep::Line, |p| {
                p.name()?;
                p.sp_keys(&[AS])?;
                p.sp();
                p.window_specification()
            })?;
        }
        Ok(simple)
    }

    fn group_by(&mut self) -> R {
        self.expect(GROUP)?;
        self.sp_keys(&[BY])?;
        if self.any(&[ALL, DISTINCT]) && !self.op_at(1, ",") && !self.op_at(1, ".") {
            self.sp();
            self.key();
        }
        self.clause_items(self.group_min(), self.list_sep(), |p| {
            if p.any(&[ROLLUP, CUBE]) {
                p.key();
                p.sp();
                return p.expr_list_in_parens();
            }
            if p.is(GROUPING) && p.is_at(1, SETS) {
                p.key();
                p.sp_keys(&[SETS])?;
                p.sp();
                return p.expr_list_in_parens();
            }
            if p.is(AUTO) {
                p.key();
                return Ok(());
            }
            p.expr_in()
        })?;
        Ok(())
    }

    fn select_item(&mut self) -> R {
        self.expr_in()?;
        if self.is(AS) && self.op_at(1, "(") {
            self.sp_keys(&[AS])?;
            self.sp();
            return self.names();
        }
        self.optional_alias()
    }

    fn aliased_expr(&mut self) -> R {
        self.expr_in()?;
        self.optional_alias()
    }

    fn optional_alias(&mut self) -> R {
        if !self.is(AS) && !self.alias_ahead() {
            return Ok(());
        }
        // An alias that does not fit goes to the next line, before a call is broken. But
        // it stays behind `OVER (..)` and the like, which are broken instead.
        let stays = self.behind_call_suffix();
        let w = if self.opts.break_alias { self.wrap() } else { self.push(Cmd::Space) };
        if self.is(AS) {
            self.key();
            self.sp_name()?;
        } else {
            self.name_with_as()?;
        }
        if self.cmds[w] != Cmd::Space {
            self.unwrap(w);
            if let Cmd::Wrap { tail, alias, .. } = &mut self.cmds[w] {
                *alias = true;
                if stays {
                    *tail = STAYS;
                }
            }
        }
        Ok(())
    }

    /// Is the previous token the end of `FILTER (..)`, `OVER (..)` or `WITHIN GROUP (..)`?
    fn behind_call_suffix(&self) -> bool {
        let last = self.pos - 1;
        let open = self.tokens[last].pair as usize;
        self.is_op(&self.tokens[last], ")")
            && open > 0
            && open + 1 < last
            && matches!(self.tokens[open - 1].kw, FILTER | OVER | GROUP)
    }

    /// Writes ` name` for an alias without `AS`, and adds the `AS`.
    fn name_with_as(&mut self) -> R {
        // What a template stands for may be something else than a name, and behind a tag like
        // `{% else %}` the name may not follow what is in front of it.
        let between = self.tokens[self.pos - 1].trail.0..self.cur().lead.1;
        if self.opts.add_as && !self.is_template() && !self.has_tag(between) {
            self.write_lead(self.cur().lead);
            self.push(Cmd::As);
            self.sp();
        }
        self.name()
    }

    /// Is the token an alias without `AS`? Many clause keywords are not reserved.
    fn alias_ahead(&self) -> bool {
        if !self.name_at(0) {
            return false;
        }
        let next = self.at(1);
        let count = next.kind == Kind::Number
            || self.is_op(next, "?")
            || self.is_op(next, ":")
            || matches!(self.text.get(next.start as usize), Some(b'$' | b'{'));
        match self.kw() {
            NO_KW => !(self.is_template() && self.cur().newlines > 0),
            LIMIT => !count && next.kw != ALL,
            OFFSET => !count,
            FETCH => !matches!(next.kw, FIRST | NEXT),
            WINDOW => !(self.name_at(1) && self.is_at(2, AS)),
            TABLESAMPLE => !matches!(next.kw, BERNOULLI | SYSTEM),
            MATCH_RECOGNIZE | PIVOT => !self.is_op(next, "("),
            MATCH => !self.nearest,
            // `SELECT 1` without a semicolon, then `SHOW TABLES` on the next line.
            kw => {
                !(self.cur().newlines > 0
                    && STATEMENT_START.contains(&kw)
                    && (next.newlines == 0 || next.kw == SELECT)
                    && matches!(next.kind, Kind::Word | Kind::Quoted))
            }
        }
    }

    /// Returns whether there is only one relation and no join.
    fn from_clause(&mut self) -> R<bool> {
        let inline = std::mem::take(&mut self.inline);
        self.expect(FROM)?;
        let indent = self.push(Cmd::Nop);
        let brk = self.push(Cmd::Space);
        let own = self.own_comment() || self.line_comment_behind_previous();
        let mut joins = self.relation()?;
        let several = self.op(",");
        while self.op(",") {
            let unit = self.claim();
            self.comma(Sep::Line);
            joins |= self.relation()?;
            self.keep(unit);
        }
        if self.opts.break_from || own || several {
            self.cmds[indent] = Cmd::Indent;
            self.cmds[brk] = if inline && !own { Cmd::Line } else { Cmd::Hard };
            self.block_end();
            self.push(Cmd::Dedent);
        }
        Ok(!several && !joins)
    }

    fn join_ahead(&self) -> bool {
        self.any(&[JOIN, CROSS, INNER, LEFT, RIGHT, FULL, NATURAL])
    }

    /// Returns whether there is a join.
    fn relation(&mut self) -> R<bool> {
        self.deeper(Self::relation_inner)
    }

    fn relation_inner(&mut self) -> R<bool> {
        self.unit(Self::sampled_relation)?;
        let mut joins = false;
        while self.join_ahead() {
            joins = true;
            self.line();
            let unit = self.claim();
            while !self.is(JOIN) {
                if !self.any(&[CROSS, INNER, LEFT, RIGHT, FULL, OUTER, NATURAL]) {
                    return Err("JOIN");
                }
                self.key();
                self.sp();
            }
            self.key();
            self.sp();
            self.sampled_relation()?;
            // Several in a row for `a JOIN b JOIN c ON .. ON ..`.
            let mut n = 0;
            loop {
                if self.is(ON) {
                    self.join_condition(n == 0)?;
                    n += 1;
                } else if self.is(USING) {
                    self.sp_keys(&[USING])?;
                    self.sp();
                    self.names()?;
                } else {
                    break;
                }
            }
            self.keep(unit);
        }
        Ok(joins)
    }

    /// `first` is not set for the second condition behind a relation.
    fn join_condition(&mut self, first: bool) -> R {
        if first && self.opts.on_style == BreakStyle::Trailing && !self.own_comment() {
            return self.condition_below_on();
        }
        // `ON` goes to the next line if the condition does not fit or has several parts.
        let g = self.open_bare();
        self.push(Cmd::Indent);
        self.line();
        let own = self.own_comment();
        self.expect(ON)?;
        self.sp();
        let chain = self.condition()?;
        let several = chain.is_some() && self.opts.break_conditions;
        if several {
            self.force(chain);
        }
        self.push(Cmd::Dedent);
        self.close(g, several || own || self.opts.break_on);
        Ok(())
    }

    /// `ON` stays, and the condition goes below it if it does not fit or has several parts.
    fn condition_below_on(&mut self) -> R {
        // The end of the line is the place of a comment behind the relation, not of one that
        // would follow the condition.
        let behind = self.line_comment_behind_previous();
        self.sp();
        self.expect(ON)?;
        let own = behind || self.own_comment() || self.line_comment_behind_previous();
        // The end of the parentheses that the condition starts with.
        let first = if self.op("(") { self.cur().pair as usize } else { 0 };
        let g = self.open_bare();
        self.push(Cmd::Indent);
        self.line();
        let chain = self.condition()?;
        let several = chain.is_some() && self.opts.break_conditions;
        if several {
            self.force(chain);
        }
        let dedent = self.push(Cmd::Dedent);
        // `ON (` if all of it is in parentheses, which are broken instead.
        let whole = first > 0 && self.pos == first + 1 && !own && !self.opts.break_on && self.opts.break_parentheses;
        if whole {
            self.cmds[g + 1] = Cmd::Space;
            self.cmds[g + 2] = Cmd::Nop;
            self.cmds[dedent] = Cmd::Nop;
        }
        self.close(g, several || own || self.opts.break_on);
        Ok(())
    }

    /// `[AS] name [(columns)]`
    fn alias(&mut self) -> R {
        let w = if self.opts.break_alias { self.wrap() } else { self.push(Cmd::Space) };
        if self.is(AS) {
            self.key();
            self.sp_name()?;
        } else {
            self.name_with_as()?;
        }
        if self.op("(") {
            self.sp();
            self.names()?;
        }
        if self.cmds[w] != Cmd::Space {
            self.unwrap(w);
        }
        Ok(())
    }

    fn optional_relation_alias(&mut self) -> R {
        if self.is(AS) || self.alias_ahead() {
            self.alias()?;
        }
        Ok(())
    }

    fn sampled_relation(&mut self) -> R {
        self.relation_primary()?;
        self.optional_relation_alias()?;
        if self.is(MATCH_RECOGNIZE) && self.op_at(1, "(") {
            self.sp();
            self.key();
            self.sp();
            self.match_recognize()?;
            self.optional_relation_alias()?;
        }
        if self.is(PIVOT) && self.op_at(1, "(") {
            self.sp();
            self.key();
            self.sp();
            self.pivot()?;
            self.optional_relation_alias()?;
        }
        if self.is(TABLESAMPLE) {
            self.sp_keys(&[TABLESAMPLE])?;
            if !self.opt_any(&[BERNOULLI, SYSTEM]) {
                return Err("BERNOULLI");
            }
            self.sp();
            self.expr_list_in_parens()?;
        }
        Ok(())
    }

    fn relation_primary(&mut self) -> R {
        let paren = self.op_at(1, "(");
        match self.kw() {
            NO_KW if self.op("(") => {
                if self.is_query(0) {
                    return self.query_in_parens(false);
                }
                return self.parens(false, |p| p.relation());
            }
            UNNEST => {
                self.key();
                self.expr_list_in_parens()?;
                self.opt(&[WITH, ORDINALITY]);
                return Ok(());
            }
            LATERAL if paren => {
                self.key();
                self.sp();
                return self.query_in_parens(false);
            }
            TABLE if paren => {
                self.key();
                return self.parens(false, |p| {
                    p.qualified_name()?;
                    p.arguments(NO_KW)?;
                    Ok(false)
                });
            }
            JSON_TABLE if paren => {
                self.key();
                return self.json_table();
            }
            NEAREST if paren && self.is_at(2, FROM) => {
                self.key();
                self.sp();
                let outer = std::mem::replace(&mut self.nearest, true);
                self.parens(false, |p| {
                    p.from_clause()?;
                    if p.is(WHERE) {
                        p.line();
                        p.condition_clause(WHERE)?;
                    }
                    p.line();
                    p.condition_clause(MATCH)?;
                    Ok(p.opts.break_table_functions)
                })?;
                self.nearest = outer;
                return Ok(());
            }
            _ => {}
        }
        self.qualified_name()?;
        self.branch()?;
        // `FOR VERSION AS OF 1`
        if self.is(FOR) && self.any_at(1, &[TIMESTAMP, VERSION]) {
            self.sp();
            self.key();
            self.sp();
            self.key();
            self.sp_keys(&[AS, OF])?;
            self.sp();
            self.value_expr()?;
        }
        Ok(())
    }

    /// `@branch`
    fn branch(&mut self) -> R {
        if self.op("@") {
            self.raw();
            self.name()?;
        }
        Ok(())
    }

    fn json_table(&mut self) -> R {
        self.parens(false, |p| {
            p.expr_in()?;
            p.json_options()?;
            if !p.op(",") {
                return Err(",");
            }
            p.comma(Sep::Line);
            p.string()?;
            p.json_options()?;
            p.line();
            p.json_columns()?;
            if p.is(PLAN) {
                p.line();
                p.key();
                p.opt(&[DEFAULT]);
                p.sp();
                p.json_plan()?;
            }
            p.json_options()?;
            Ok(p.opts.break_table_functions)
        })
    }

    fn json_columns(&mut self) -> R {
        self.expect(COLUMNS)?;
        self.sp();
        self.parens(false, |p| {
            p.list(Sep::Line, |p| {
                if p.is(NESTED) && (p.is_at(1, PATH) || p.at(1).kind == Kind::Str) {
                    p.key();
                    p.opt(&[PATH]);
                    p.sp_string()?;
                    if p.opt(&[AS]) {
                        p.sp_name()?;
                    }
                    p.sp();
                    return p.json_columns();
                }
                p.name()?;
                if p.opt(&[FOR, ORDINALITY]) {
                    return Ok(());
                }
                p.sp();
                p.data_type()?;
                let g = p.open_bare();
                p.push(Cmd::Indent);
                p.json_options()?;
                if p.opt(&[PATH]) {
                    p.sp_string()?;
                }
                p.json_options()?;
                p.push(Cmd::Dedent);
                p.close(g, false);
                Ok(())
            })
            .map(|_| p.opts.break_table_functions)
        })
    }

    fn json_plan(&mut self) -> R {
        self.parens(false, |p| {
            loop {
                if p.op("(") {
                    p.json_plan()?;
                } else if p.any(&[OUTER, INNER, UNION, CROSS]) {
                    p.key();
                } else {
                    p.name()?;
                }
                if p.op(",") {
                    p.comma(Sep::Line);
                } else if p.op(")") {
                    return Ok(false);
                } else {
                    p.sp();
                }
            }
        })
    }

    fn pivot(&mut self) -> R {
        self.parens(false, |p| {
            p.list(Sep::Line, Self::aliased_expr)?;
            p.line();
            p.expect(FOR)?;
            p.sp();
            if p.op("(") {
                p.parens(false, |p| p.list(Sep::Line, Self::qualified_name).map(|_| false))?;
            } else {
                p.qualified_name()?;
            }
            p.sp_keys(&[IN])?;
            p.sp();
            p.parens(false, |p| p.list(Sep::Line, Self::aliased_expr).map(|_| false))?;
            if p.is(GROUP) {
                p.line();
                p.group_by()?;
            }
            Ok(p.opts.break_table_functions)
        })
    }

    // ---- row pattern matching ----

    fn match_recognize(&mut self) -> R {
        self.parens(false, |p| {
            let mut first = true;
            let mut next = |p: &mut Self| {
                if !std::mem::take(&mut first) {
                    p.line();
                }
            };
            if p.is(PARTITION) {
                next(p);
                p.partition_by()?;
            }
            if p.is(ORDER) {
                next(p);
                p.order_by()?;
            }
            if p.is(MEASURES) {
                next(p);
                p.measures()?;
            }
            if p.any(&[ONE, ALL]) {
                next(p);
                p.key();
                if !p.opt_any(&[ROW, ROWS]) {
                    return Err("ROW");
                }
                p.sp_keys(&[PER, MATCH])?;
                if p.opt_any(&[SHOW, OMIT]) {
                    p.sp_keys(&[EMPTY, MATCHES])?;
                } else {
                    p.opt(&[WITH, UNMATCHED, ROWS]);
                }
            }
            // The first clause may be missing, so there can be a leading break here.
            if first {
                p.cmds.push(Cmd::Nop);
                p.pattern_clauses_from(true)?;
            } else {
                p.pattern_clauses()?;
            }
            Ok(p.opts.break_table_functions)
        })
    }

    fn measures(&mut self) -> R {
        self.expect(MEASURES)?;
        self.clause_items(self.set_min(), Sep::Line, |p| {
            p.expr_in()?;
            p.sp_keys(&[AS])?;
            p.sp_name()
        })?;
        Ok(())
    }

    fn pattern_clauses(&mut self) -> R<bool> {
        self.pattern_clauses_from(false)
    }

    /// `AFTER MATCH .. PATTERN .. SUBSET .. DEFINE ..`; returns whether there were any.
    fn pattern_clauses_from(&mut self, mut first: bool) -> R<bool> {
        let start = self.pos;
        let mut next = |p: &mut Self| {
            if !std::mem::take(&mut first) {
                p.line();
            }
        };
        if self.is(AFTER) {
            next(self);
            self.key();
            self.sp_keys(&[MATCH, SKIP])?;
            if !self.opt(&[PAST, LAST, ROW]) {
                self.sp_keys(&[TO])?;
                if !self.opt(&[NEXT, ROW]) {
                    if self.any(&[FIRST, LAST]) && self.name_at(1) && !self.any_at(1, &[PATTERN, INITIAL, SEEK]) {
                        self.sp();
                        self.key();
                    }
                    self.sp_name()?;
                }
            }
        }
        if self.any(&[INITIAL, SEEK]) {
            next(self);
            self.key();
        }
        if self.is(PATTERN) {
            next(self);
            self.key();
            self.sp();
            self.row_pattern()?;
        }
        if self.is(SUBSET) {
            next(self);
            self.key();
            self.clause_items(self.set_min(), Sep::Line, |p| {
                p.name()?;
                p.sp();
                p.expect_op("=")?;
                p.sp();
                p.names()
            })?;
        }
        if self.is(DEFINE) {
            next(self);
            self.key();
            self.clause_items(self.set_min(), Sep::Line, |p| {
                p.name()?;
                p.sp_keys(&[AS])?;
                p.sp_expr()
            })?;
        }
        Ok(self.pos > start)
    }

    /// `(A B+ (C | D)*?)`
    fn row_pattern(&mut self) -> R {
        self.parens(false, |p| {
            p.row_pattern_body(")")?;
            Ok(false)
        })
    }

    fn row_pattern_body(&mut self, end: &'static str) -> R {
        let mut first = true;
        while !self.op(end) {
            let quantifier = ["*", "+", "?"].iter().any(|q| self.op(q));
            if quantifier {
                self.raw();
                continue;
            }
            if self.op("{") {
                while !self.op("}") {
                    if self.op(",") {
                        self.raw();
                        if !self.op("}") {
                            self.sp();
                        }
                    } else if self.op("{") || self.cur().kind == Kind::Number {
                        self.raw();
                    } else {
                        return Err("}");
                    }
                }
                self.raw();
                continue;
            }
            if !first {
                self.push(Cmd::Pack);
            }
            first = false;
            if self.op("(") {
                self.row_pattern()?;
            } else if self.op("{-") {
                self.raw();
                self.sp();
                self.deeper(|p| p.row_pattern_body("-}"))?;
                self.sp();
                self.raw();
            } else if self.is(PERMUTE) && self.op_at(1, "(") {
                self.key();
                self.row_pattern()?;
            } else if self.op(",") {
                // In `PERMUTE(A, B)`; undo the space in front of the comma.
                self.cmds.pop();
                self.raw();
            } else if self.op("|") || self.op("^") || self.op("$") || self.op("||") {
                self.raw();
            } else {
                self.name()?;
            }
        }
        Ok(())
    }

    // ---- statements ----

    pub fn statement(&mut self) -> R {
        self.deeper(Self::statement_inner)?;
        if self.overrun {
            return Err("more");
        }
        Ok(())
    }

    fn statement_inner(&mut self) -> R {
        match self.kw() {
            SELECT | WITH | VALUES | TABLE => self.query().map(|_| ()),
            NO_KW if self.op("(") => {
                // `(SELECT 1) UNION (SELECT 2)`
                self.query().map(|_| ())
            }
            INSERT => self.insert(),
            UPDATE => self.update(),
            DELETE => {
                self.key();
                self.sp_keys(&[FROM])?;
                self.sp_qualified_name()?;
                self.branch()?;
                self.optional_where()
            }
            MERGE => self.merge(),
            CREATE => self.create(),
            DROP => self.drop(),
            ALTER => self.alter(),
            FUNCTION => self.function_specification(),
            EXPLAIN => self.explain(),
            CALL => {
                self.key();
                self.sp_qualified_name()?;
                self.arguments(NO_KW)
            }
            ANALYZE => {
                self.key();
                self.sp_qualified_name()?;
                self.optional_properties()
            }
            TRUNCATE => {
                self.key();
                self.sp_keys(&[TABLE])?;
                self.sp_qualified_name()
            }
            REFRESH => {
                self.key();
                self.sp_keys(&[MATERIALIZED, VIEW])?;
                self.sp_qualified_name()
            }
            COMMENT => {
                self.key();
                self.sp_keys(&[ON])?;
                self.opt(&[MATERIALIZED]);
                if !self.opt_any(&[TABLE, VIEW, COLUMN]) {
                    return Err("TABLE");
                }
                self.sp_qualified_name()?;
                self.below_if_long(|p| {
                    p.expect(IS)?;
                    if p.opt(&[NULL]) {
                        return Ok(());
                    }
                    p.sp_string()
                })
            }
            USE => {
                self.key();
                self.sp_qualified_name()
            }
            SHOW => self.show(),
            DESCRIBE | DESC => {
                self.key();
                if self.is(OUTPUT) && self.is_query_in(1, true) {
                    self.sp_keys(&[OUTPUT])?;
                    self.sp();
                    return self.query_in_parens(true);
                }
                if self.any(&[INPUT, OUTPUT]) && self.name_at(1) {
                    self.sp();
                    self.key();
                }
                self.sp_qualified_name()
            }
            SET => self.set(),
            RESET => {
                self.key();
                self.sp_keys(&[SESSION])?;
                if self.is(AUTHORIZATION) && !self.op_at(1, ".") {
                    return self.sp_keys(&[AUTHORIZATION]);
                }
                self.sp_qualified_name()
            }
            START => self.start_transaction(),
            COMMIT | ROLLBACK => {
                self.key();
                self.opt(&[WORK]);
                Ok(())
            }
            PREPARE => {
                self.key();
                self.sp_name()?;
                self.sp_keys(&[FROM])?;
                self.push(Cmd::Hard);
                self.statement()
            }
            DEALLOCATE => {
                self.key();
                self.sp_keys(&[PREPARE])?;
                self.sp_name()
            }
            EXECUTE => {
                self.key();
                if self.is(IMMEDIATE) && self.at(1).kind == Kind::Str {
                    self.sp_keys(&[IMMEDIATE])?;
                    self.sp_string()?;
                } else {
                    self.sp_name()?;
                }
                if self.is(USING) {
                    let g = self.open_bare();
                    self.line();
                    self.key();
                    self.clause_items(usize::MAX, Sep::Line, Self::expr_in)?;
                    self.close(g, false);
                }
                Ok(())
            }
            GRANT | REVOKE | DENY => self.grant(),
            _ => Err("statement"),
        }
    }

    /// The rest of a statement, which goes to the next line as a whole if it does not fit.
    fn below_if_long(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let g = self.open_bare();
        self.push(Cmd::Indent);
        self.line();
        f(self)?;
        self.push(Cmd::Dedent);
        self.close(g, false);
        Ok(())
    }

    fn optional_where(&mut self) -> R {
        if self.is(WHERE) {
            self.line();
            self.condition_clause(WHERE)?;
        }
        Ok(())
    }

    fn insert(&mut self) -> R {
        self.expect(INSERT)?;
        self.sp_keys(&[INTO])?;
        self.sp_qualified_name()?;
        self.branch()?;
        if self.op("(") && !self.is_query_in(0, true) {
            self.sp();
            self.names()?;
        }
        self.push(Cmd::Hard);
        self.query().map(|_| ())
    }

    fn assignment(&mut self) -> R {
        self.qualified_name()?;
        self.sp();
        self.expect_op("=")?;
        if self.opt(&[DEFAULT]) {
            return Ok(());
        }
        self.sp_expr()
    }

    fn update(&mut self) -> R {
        self.expect(UPDATE)?;
        self.sp_qualified_name()?;
        self.branch()?;
        self.line();
        self.expect(SET)?;
        self.clause_items(self.set_min(), Sep::Line, Self::assignment)?;
        self.optional_where()
    }

    fn merge(&mut self) -> R {
        self.expect(MERGE)?;
        self.sp_keys(&[INTO])?;
        self.sp_qualified_name()?;
        self.branch()?;
        if self.is(AS) || self.name_at(0) {
            self.alias()?;
        }
        self.line();
        self.expect(USING)?;
        self.sp();
        self.relation()?;
        if self.is(ON) {
            self.join_condition(true)?;
        }
        while self.is(WHEN) {
            self.push(Cmd::Hard);
            let unit = self.claim();
            let when = self.open();
            self.key();
            self.opt(&[NOT]);
            self.sp_keys(&[MATCHED])?;
            if self.is(AND) {
                self.push(Cmd::Indent);
                self.line();
                self.key();
                self.sp();
                let chain = self.expr()?;
                // One level is enough for all conditions.
                if let Some(c) = chain {
                    let end = self.cmds.len() - 1;
                    self.cmds[c.group] = Cmd::Nop;
                    self.cmds[end] = Cmd::Nop;
                }
                self.push(Cmd::Dedent);
                self.line();
            } else {
                self.sp();
            }
            self.expect(THEN)?;
            self.close(when, false);
            if self.is(DELETE) && !self.opts.break_merge {
                self.follow(true, After::Then, 0, |p| p.expect(DELETE))?;
            }
            self.push(Cmd::Indent);
            match self.kw() {
                _ if self.tokens[self.pos - 1].kw == DELETE => {}
                DELETE => {
                    self.push(Cmd::Hard);
                    self.key();
                }
                UPDATE => {
                    self.push(Cmd::Hard);
                    self.key();
                    self.sp_keys(&[SET])?;
                    self.clause_items(self.set_min(), Sep::Line, Self::assignment)?;
                }
                _ => {
                    self.push(Cmd::Hard);
                    self.expect(INSERT)?;
                    if self.op("(") {
                        self.sp();
                        self.names()?;
                    }
                    self.line();
                    self.expect(VALUES)?;
                    self.clause_items(self.values_min(false), Sep::Line, Self::expr_list_in_parens)?;
                }
            }
            self.keep(unit);
            self.block_end();
            self.push(Cmd::Dedent);
        }
        Ok(())
    }

    fn property(&mut self) -> R {
        self.name()?;
        self.sp();
        self.expect_op("=")?;
        if self.is(DEFAULT) && (self.op_at(1, ",") || self.op_at(1, ")") || self.at(1).kind == Kind::Eof) {
            return self.sp_keys(&[DEFAULT]);
        }
        self.sp_expr()
    }

    /// `(a = 1, b = 2)`
    fn properties(&mut self) -> R {
        self.parens(false, |p| p.list(Sep::Line, Self::property).map(|_| p.opts.break_properties))
    }

    /// `WITH (..)` on its own line.
    fn optional_properties(&mut self) -> R {
        if self.is(WITH) && self.op_at(1, "(") {
            self.push(Cmd::Hard);
            self.key();
            self.sp();
            self.properties()?;
        }
        Ok(())
    }

    fn principal(&mut self) -> R {
        if self.any(&[USER, ROLE]) && self.name_at(1) {
            self.key();
            self.sp();
        } else if self.is(CURRENT_USER) || self.is(CURRENT_ROLE) {
            self.key();
            return Ok(());
        }
        self.name()
    }

    fn optional_comment(&mut self) -> R {
        if self.is(COMMENT) {
            self.push(Cmd::Hard);
            self.key();
            self.sp_string()?;
        }
        Ok(())
    }

    fn create(&mut self) -> R {
        self.expect(CREATE)?;
        self.opt(&[OR, REPLACE]);
        match self.kw() {
            FUNCTION => {
                self.sp();
                return self.function_specification();
            }
            MATERIALIZED | VIEW => {
                self.opt(&[MATERIALIZED]);
                self.sp_keys(&[VIEW])?;
                self.opt(&[IF, NOT, EXISTS]);
                self.sp_qualified_name()?;
                let start = self.pos;
                loop {
                    match self.kw() {
                        COMMENT => self.optional_comment()?,
                        WITH if self.op_at(1, "(") => self.optional_properties()?,
                        GRACE => {
                            self.push(Cmd::Hard);
                            self.key();
                            self.sp_keys(&[PERIOD])?;
                            self.sp_expr()?;
                        }
                        WHEN => {
                            self.push(Cmd::Hard);
                            self.key();
                            self.sp_keys(&[STALE])?;
                            if !self.opt_any(&[INLINE, FAIL]) {
                                return Err("INLINE");
                            }
                        }
                        SECURITY => {
                            self.push(Cmd::Hard);
                            self.key();
                            if !self.opt_any(&[DEFINER, INVOKER]) {
                                return Err("DEFINER");
                            }
                        }
                        _ => break,
                    }
                }
                return self.as_query(self.pos == start);
            }
            TABLE => return self.create_table(),
            CATALOG => {
                self.sp_keys(&[CATALOG])?;
                self.opt(&[IF, NOT, EXISTS]);
                self.sp_name()?;
                self.sp_keys(&[USING])?;
                self.sp_name()?;
                self.optional_comment()?;
            }
            SCHEMA => {
                self.sp_keys(&[SCHEMA])?;
                self.opt(&[IF, NOT, EXISTS]);
                self.sp_qualified_name()?;
            }
            BRANCH => {
                self.sp_keys(&[BRANCH])?;
                self.opt(&[IF, NOT, EXISTS]);
                self.sp_name()?;
                self.optional_properties()?;
                self.sp_keys(&[IN, TABLE])?;
                self.sp_qualified_name()?;
                if self.opt(&[FROM]) {
                    self.sp_name()?;
                }
                return Ok(());
            }
            ROLE => {
                self.sp_keys(&[ROLE])?;
                self.sp_name()?;
                if self.opt(&[WITH, ADMIN]) {
                    self.sp();
                    self.principal()?;
                }
                return self.in_catalog();
            }
            _ => return Err("TABLE"),
        }
        if self.is(AUTHORIZATION) {
            self.sp_keys(&[AUTHORIZATION])?;
            self.sp();
            self.principal()?;
        }
        self.optional_properties()
    }

    /// `AS query`; `inline` puts `AS` behind what comes before it.
    fn as_query(&mut self, inline: bool) -> R {
        self.push(if inline { Cmd::Space } else { Cmd::Hard });
        self.expect(AS)?;
        self.push(Cmd::Hard);
        self.query().map(|_| ())
    }

    fn create_table(&mut self) -> R {
        self.sp_keys(&[TABLE])?;
        self.opt(&[IF, NOT, EXISTS]);
        self.sp_qualified_name()?;
        let mut inline = true;
        if self.op("(") {
            self.sp();
            self.parens(false, |p| {
                // Column names only (`CREATE TABLE t (a, b) AS ..`) may share a line.
                let first = p.pos;
                p.list(Sep::Line, Self::table_element)?;
                let names = p.tokens[first..p.pos]
                    .iter()
                    .all(|t| matches!(t.kind, Kind::Word | Kind::Quoted) != p.is_op(t, ","));
                let plain = names && p.tokens[first..p.pos].iter().filter(|t| t.kind != Kind::Op).count() * 2
                    == p.pos - first + 1;
                Ok(!plain && p.opts.break_columns)
            })?;
        }
        if self.is(COMMENT) {
            inline = false;
            self.optional_comment()?;
        }
        if self.is(WITH) {
            inline = false;
            self.optional_properties()?;
        }
        if self.is(AS) {
            self.as_query(inline)?;
            if self.is(WITH) {
                self.push(Cmd::Hard);
                self.key();
                self.opt(&[NO]);
                self.sp_keys(&[DATA])?;
            }
        }
        Ok(())
    }

    fn table_element(&mut self) -> R {
        if self.is(LIKE) {
            self.key();
            self.sp_qualified_name()?;
            if self.opt_any(&[INCLUDING, EXCLUDING]) {
                self.sp_keys(&[PROPERTIES])?;
            }
            return Ok(());
        }
        if self.name_at(0) && (self.op_at(1, ",") || self.op_at(1, ")")) {
            return self.name();
        }
        self.column_definition()
    }

    fn column_definition(&mut self) -> R {
        self.qualified_name()?;
        self.sp();
        self.data_type()?;
        // `COMMENT` and what follows go to the next line if they do not fit.
        let mut group = None;
        loop {
            if self.opt(&[DEFAULT]) {
                self.sp();
                self.value_expr()?;
            } else if self.opt(&[NOT, NULL]) {
            } else if self.is(COMMENT) {
                if group.is_none() {
                    group = Some(self.open_bare());
                    self.push(Cmd::Indent);
                }
                self.line();
                self.key();
                self.sp_string()?;
            } else if self.is(WITH) && self.op_at(1, "(") {
                self.push(if group.is_some() { Cmd::Line } else { Cmd::Space });
                self.key();
                self.sp();
                self.parens(false, |p| p.list(Sep::Line, Self::property).map(|_| false))?;
            } else {
                break;
            }
        }
        if let Some(g) = group {
            self.push(Cmd::Dedent);
            self.close(g, false);
        }
        Ok(())
    }

    fn drop(&mut self) -> R {
        self.expect(DROP)?;
        let kw = self.kw();
        self.opt(&[MATERIALIZED]);
        if !self.opt_any(&[TABLE, VIEW, SCHEMA, CATALOG, FUNCTION, ROLE, BRANCH]) {
            return Err("TABLE");
        }
        self.opt(&[IF, EXISTS]);
        self.sp_qualified_name()?;
        match kw {
            FUNCTION => {
                if self.op("(") {
                    self.function_parameters()?;
                }
            }
            BRANCH => {
                self.sp_keys(&[IN, TABLE])?;
                self.sp_qualified_name()?;
            }
            ROLE => self.in_catalog()?,
            _ => {
                self.opt_any(&[CASCADE, RESTRICT]);
            }
        }
        Ok(())
    }

    fn in_catalog(&mut self) -> R {
        if self.opt(&[IN]) {
            self.sp_name()?;
        }
        Ok(())
    }

    fn alter(&mut self) -> R {
        self.expect(ALTER)?;
        let table = self.is(TABLE);
        if self.is(BRANCH) {
            self.sp_keys(&[BRANCH])?;
            self.sp_name()?;
            self.sp_keys(&[IN, TABLE])?;
            self.sp_qualified_name()?;
            return self.below_if_long(|p| {
                p.expect(FAST)?;
                p.sp_keys(&[FORWARD, TO])?;
                p.sp_name()
            });
        }
        if !self.opt(&[MATERIALIZED, VIEW]) {
            // The grammar allows any word here, for example ROLE.
            self.sp();
            self.key();
        }
        self.opt(&[IF, EXISTS]);
        self.sp_qualified_name()?;
        if self.is(SET) && self.is_at(1, PROPERTIES) {
            self.sp_keys(&[SET, PROPERTIES])?;
            self.clause_items(self.set_min(), Sep::Line, Self::property)?;
            return Ok(());
        }
        if self.is(EXECUTE) {
            self.sp_keys(&[EXECUTE])?;
            self.sp_name()?;
            if self.op("(") {
                self.arguments(NO_KW)?;
            }
            return self.optional_where();
        }
        self.below_if_long(|p| p.alter_action(table))
    }

    fn alter_action(&mut self, table: bool) -> R {
        match self.kw() {
            RENAME => {
                self.key();
                if table && self.opt(&[COLUMN]) {
                    self.opt(&[IF, EXISTS]);
                    self.sp_qualified_name()?;
                }
                self.sp_keys(&[TO])?;
                self.sp_qualified_name()
            }
            REFRESH => self.expect(REFRESH),
            ADD => {
                self.key();
                self.sp_keys(&[COLUMN])?;
                self.opt(&[IF, NOT, EXISTS]);
                self.sp();
                self.column_definition()?;
                if self.opt(&[AFTER]) {
                    return self.sp_name();
                }
                self.opt_any(&[FIRST, LAST]);
                Ok(())
            }
            DROP => {
                self.key();
                self.sp_keys(&[COLUMN])?;
                self.opt(&[IF, EXISTS]);
                self.sp_qualified_name()
            }
            ALTER => {
                self.key();
                self.sp_keys(&[COLUMN])?;
                self.sp_qualified_name()?;
                if self.opt(&[DROP, DEFAULT]) || self.opt(&[DROP, NOT, NULL]) {
                    return Ok(());
                }
                if self.opt(&[SET, DEFAULT]) {
                    return self.sp_expr();
                }
                self.sp_keys(&[SET, DATA, TYPE])?;
                self.sp();
                self.data_type()
            }
            SET => {
                self.key();
                self.sp_keys(&[AUTHORIZATION])?;
                self.sp();
                self.principal()
            }
            _ => Err("action"),
        }
    }

    fn explain(&mut self) -> R {
        self.expect(EXPLAIN)?;
        if self.opt(&[ANALYZE]) {
            self.opt(&[VERBOSE]);
        } else if self.op("(") && !self.is_query(0) {
            self.sp();
            self.parens(false, |p| {
                p.list(Sep::Line, |p| {
                    if !p.any(&[FORMAT, TYPE]) {
                        return Err("FORMAT");
                    }
                    p.key();
                    if !p.opt_any(&[TEXT, GRAPHVIZ, JSON, LOGICAL, DISTRIBUTED, VALIDATE, IO]) {
                        return Err("TEXT");
                    }
                    Ok(())
                })
                .map(|_| false)
            })?;
        }
        self.push(Cmd::Hard);
        self.statement()
    }

    fn show(&mut self) -> R {
        self.expect(SHOW)?;
        if self.is(CREATE) {
            self.sp_keys(&[CREATE])?;
            self.opt(&[MATERIALIZED]);
            if !self.opt_any(&[TABLE, VIEW, SCHEMA, FUNCTION]) {
                return Err("TABLE");
            }
            return self.sp_qualified_name();
        }
        if self.is(STATS) {
            self.sp_keys(&[STATS, FOR])?;
            self.sp();
            if self.op("(") {
                return self.query_in_parens(true);
            }
            return self.qualified_name();
        }
        if self.is(BRANCHES) {
            self.sp_keys(&[BRANCHES])?;
            if !self.opt_any(&[FROM, IN]) {
                return Err("FROM");
            }
            self.sp_keys(&[TABLE])?;
            return self.sp_qualified_name();
        }
        if self.is(GRANTS) {
            self.sp_keys(&[GRANTS])?;
            if self.opt(&[ON]) {
                self.grant_object()?;
            }
            return Ok(());
        }
        let known = self.opt(&[CURRENT, ROLES])
            || self.opt(&[ROLE, GRANTS])
            || self.opt_any(&[TABLES, SCHEMAS, CATALOGS, COLUMNS, ROLES, FUNCTIONS, SESSION]);
        if !known {
            return Err("TABLES");
        }
        if self.opt_any(&[FROM, IN]) {
            self.sp_qualified_name()?;
        }
        if self.opt(&[LIKE]) {
            self.sp_string()?;
            if self.opt(&[ESCAPE]) {
                self.sp_string()?;
            }
        }
        Ok(())
    }

    fn set(&mut self) -> R {
        self.expect(SET)?;
        match self.kw() {
            ROLE => {
                self.sp_keys(&[ROLE])?;
                if self.any(&[ALL, NONE]) {
                    self.sp();
                    self.key();
                } else {
                    self.sp_name()?;
                }
                self.in_catalog()
            }
            TIME => {
                self.sp_keys(&[TIME, ZONE])?;
                if self.is(LOCAL) {
                    return self.sp_keys(&[LOCAL]);
                }
                self.sp_expr()
            }
            PATH => {
                self.sp_keys(&[PATH])?;
                self.clause_items(usize::MAX, Sep::Line, Self::qualified_name)?;
                Ok(())
            }
            _ => {
                self.sp_keys(&[SESSION])?;
                if self.is(AUTHORIZATION) && !self.op_at(1, ".") {
                    self.sp_keys(&[AUTHORIZATION])?;
                    self.sp();
                    return if self.cur().kind == Kind::Str { self.string() } else { self.name() };
                }
                self.clause_items(usize::MAX, Sep::Line, Self::assignment)?;
                Ok(())
            }
        }
    }

    fn start_transaction(&mut self) -> R {
        self.expect(START)?;
        self.sp_keys(&[TRANSACTION])?;
        if self.at_statement_end() {
            return Ok(());
        }
        self.sp();
        self.short_list(|p| {
            if p.is(ISOLATION) {
                p.key();
                p.sp_keys(&[LEVEL])?;
                if p.opt(&[READ]) {
                    return if p.opt_any(&[UNCOMMITTED, COMMITTED]) { Ok(()) } else { Err("COMMITTED") };
                }
                if p.opt(&[REPEATABLE, READ]) || p.opt(&[SERIALIZABLE]) {
                    return Ok(());
                }
                return Err("isolation level");
            }
            p.expect(READ)?;
            if !p.opt_any(&[ONLY, WRITE]) {
                return Err("ONLY");
            }
            Ok(())
        })
    }

    fn grant_object(&mut self) -> R {
        if self.is(BRANCH) && self.is_at(2, IN) {
            self.sp_keys(&[BRANCH])?;
            self.sp_name()?;
            self.sp_keys(&[IN])?;
        }
        // An entity kind can be any word: it is one if a name follows.
        if self.is(TABLE) || self.name_at(0) && self.name_at(1) && (!self.is_at(1, TO) || self.is_at(2, TO)) {
            self.sp();
            self.key();
        }
        self.sp_qualified_name()
    }

    fn grant(&mut self) -> R {
        let revoke = self.is(REVOKE);
        let g = self.open();
        self.key();
        self.push(Cmd::Indent);
        if self.any(&[ADMIN, GRANT]) && self.is_at(1, OPTION) {
            self.sp();
            self.key();
            self.sp_keys(&[OPTION, FOR])?;
        }
        if !self.opt(&[ALL, PRIVILEGES]) {
            // Roles and privileges look the same until ON shows up.
            let mut n = 0;
            while !self.any_at(n, &[ON, TO, FROM]) && self.at(n).kind != Kind::Eof && !self.op_at(n, ";") {
                n += 1;
            }
            let privileges = self.is_at(n, ON);
            self.sp();
            self.list(Sep::Pack, |p| {
                if p.is(CREATE) && p.is_at(1, BRANCH) {
                    p.key();
                    return p.sp_keys(&[BRANCH]);
                }
                if privileges || p.any(&[SELECT, INSERT, DELETE, UPDATE, CREATE]) {
                    if p.cur().kind != Kind::Word {
                        return p.name();
                    }
                    p.key();
                    return Ok(());
                }
                p.name()
            })?;
        }
        if self.is(ON) {
            self.line();
            self.key();
            self.grant_object()?;
        }
        self.line();
        self.expect(if revoke { FROM } else { TO })?;
        self.sp();
        self.list(Sep::Pack, Self::principal)?;
        if self.is(WITH) {
            self.line();
            self.key();
            if !self.opt_any(&[ADMIN, GRANT]) {
                return Err("GRANT");
            }
            self.sp_keys(&[OPTION])?;
        }
        if self.is(GRANTED) {
            self.line();
            self.key();
            self.sp_keys(&[BY])?;
            self.sp();
            self.principal()?;
        }
        self.in_catalog()?;
        self.push(Cmd::Dedent);
        self.close(g, false);
        Ok(())
    }

    // ---- SQL routines ----

    fn function_parameters(&mut self) -> R {
        self.parens(false, |p| p.list(Sep::Line, Self::row_field).map(|_| false))
    }

    fn function_specification(&mut self) -> R {
        // Parts of a short function share a line if `break_functions` is off.
        let brk = if self.opts.break_functions { Cmd::Hard } else { Cmd::Line };
        let (indent, dedent) =
            if self.opts.indent_functions { (Cmd::Indent, Cmd::Dedent) } else { (Cmd::Nop, Cmd::Nop) };
        let all = self.open();
        self.expect(FUNCTION)?;
        self.sp_qualified_name()?;
        self.function_parameters()?;
        self.push(indent);
        self.push(brk);
        self.expect(RETURNS)?;
        self.sp();
        self.data_type()?;
        loop {
            match self.kw() {
                LANGUAGE => {
                    self.push(brk);
                    self.key();
                    // The name of the language is an identifier.
                    self.sp_name()?;
                }
                NOT | DETERMINISTIC => {
                    self.push(brk);
                    if self.is(NOT) {
                        self.key();
                        self.sp();
                    }
                    self.expect(DETERMINISTIC)?;
                }
                RETURNS => {
                    self.push(brk);
                    self.key();
                    self.sp_keys(&[NULL, ON, NULL, INPUT])?;
                }
                CALLED => {
                    self.push(brk);
                    self.key();
                    self.sp_keys(&[ON, NULL, INPUT])?;
                }
                SECURITY => {
                    self.push(brk);
                    self.key();
                    if !self.opt_any(&[DEFINER, INVOKER]) {
                        return Err("DEFINER");
                    }
                }
                COMMENT => self.optional_comment()?,
                WITH if self.op_at(1, "(") => self.optional_properties()?,
                _ => break,
            }
        }
        if self.is(AS) {
            self.push(brk);
            self.key();
            self.sp();
            if self.cur().kind != Kind::Dollar {
                return Err("$$");
            }
            self.raw();
            self.push(dedent);
            self.close(all, false);
            return Ok(());
        }
        self.push(brk);
        let unit = self.claim();
        self.control_statement()?;
        self.keep(unit);
        self.push(dedent);
        self.close(all, false);
        Ok(())
    }

    /// Statements up to the keyword that closes the block, each on its own line.
    /// Returns the number of statements and whether one of them is a block.
    fn statement_list(&mut self) -> R<(usize, bool)> {
        let mut n = 0;
        let mut block = false;
        while !self.any(&[END, ELSE, ELSEIF, WHEN, UNTIL]) || self.is(UNTIL) && self.op_at(1, ":") {
            if n > 0 {
                let blank = self.had_blank(0);
                self.push(if blank { Cmd::Blank } else { Cmd::Hard });
            }
            n += 1;
            let unit = self.claim();
            if self.is(DECLARE) {
                self.key();
                self.sp();
                self.short_list(Self::name)?;
                self.sp();
                self.data_type()?;
                if self.opt(&[DEFAULT]) {
                    self.sp_expr()?;
                }
            } else {
                block |= self.deeper(Self::control_statement)?;
            }
            self.expect_op(";")?;
            self.keep(unit);
        }
        self.block_end();
        Ok((n, block))
    }

    /// An indented list of statements, starting on a new line.
    fn block(&mut self) -> R {
        self.push(Cmd::Indent);
        self.push(Cmd::Hard);
        self.statement_list()?;
        self.push(Cmd::Dedent);
        self.push(Cmd::Hard);
        Ok(())
    }

    /// Returns whether the statement contains other statements.
    fn control_statement(&mut self) -> R<bool> {
        if self.name_at(0) && self.op_at(1, ":") {
            self.name()?;
            self.raw();
            self.sp();
        }
        let kw = self.kw();
        match kw {
            RETURN => {
                if self.opts.break_return {
                    self.key_with_value(After::Else, 0)?;
                } else {
                    self.key();
                    self.sp_expr()?;
                }
                return Ok(false);
            }
            SET => {
                self.key();
                self.sp();
                self.assignment()?;
                return Ok(false);
            }
            ITERATE | LEAVE => {
                self.key();
                self.sp_name()?;
                return Ok(false);
            }
            BEGIN => {
                self.key();
                self.block()?;
                self.expect(END)?;
            }
            LOOP => {
                self.key();
                self.block()?;
                self.expect(END)?;
                self.sp_keys(&[LOOP])?;
            }
            WHILE => {
                self.control_condition(DO)?;
                self.block()?;
                self.expect(END)?;
                self.sp_keys(&[WHILE])?;
            }
            REPEAT => {
                self.key();
                self.block()?;
                let g = self.open();
                self.expect(UNTIL)?;
                self.condition_below()?;
                self.close(g, false);
                self.push(Cmd::Hard);
                self.expect(END)?;
                self.sp_keys(&[REPEAT])?;
            }
            IF => {
                self.control_condition(THEN)?;
                self.block()?;
                while self.is(ELSEIF) {
                    self.control_condition(THEN)?;
                    self.block()?;
                }
                if self.is(ELSE) {
                    self.key();
                    self.block()?;
                }
                self.expect(END)?;
                self.sp_keys(&[IF])?;
            }
            CASE => {
                self.key();
                if !self.is(WHEN) {
                    self.sp_expr()?;
                }
                self.push(Cmd::Indent);
                while self.any(&[WHEN, ELSE]) {
                    self.push(Cmd::Hard);
                    if self.is(WHEN) {
                        self.control_condition(THEN)?;
                    } else {
                        self.key();
                    }
                    let g = self.open_bare();
                    self.push(Cmd::Indent);
                    self.line();
                    self.statement_list()?;
                    self.push(Cmd::Dedent);
                    self.close(g, true);
                }
                self.push(Cmd::Dedent);
                self.push(Cmd::Hard);
                self.expect(END)?;
                self.sp_keys(&[CASE])?;
            }
            _ => return Err("statement"),
        }
        Ok(true)
    }
}
