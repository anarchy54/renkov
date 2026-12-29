//! Formatter for Trino SQL.
//!
//! Every statement is formatted on its own. A statement that cannot be parsed is
//! left exactly as it was and reported, and so is a statement whose formatted text
//! would not consist of the same tokens and comments. Formatting can therefore
//! change white space and the case of keywords and add a missing `AS` in front of an
//! alias, but never change the meaning.

#[cfg(test)]
mod tests;

mod keywords;
mod lexer;
mod parser;
mod printer;

use keywords::*;
use lexer::{Kind, Lexed, Token};
use printer::{Printer, Source};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Case {
    Upper,
    Lower,
    Preserve,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CommaStyle {
    Trailing,
    Leading,
}

#[derive(Clone, Debug)]
pub struct Options {
    pub line_width: u32,
    pub indent_width: u32,
    pub use_tabs: bool,
    pub keyword_case: Case,
    pub type_case: Case,
    pub function_case: Case,
    pub comma_style: CommaStyle,
    /// Never leave these clauses on one line, even if they are short.
    pub break_select: bool,
    pub break_from: bool,
    /// `WHERE` and `HAVING`.
    pub break_where: bool,
    pub break_case: bool,
    /// Write `AS` in front of every alias.
    pub add_as: bool,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            line_width: 100,
            indent_width: 4,
            use_tabs: false,
            keyword_case: Case::Upper,
            type_case: Case::Upper,
            function_case: Case::Lower,
            comma_style: CommaStyle::Trailing,
            break_select: true,
            break_from: true,
            break_where: true,
            break_case: true,
            add_as: true,
        }
    }
}

impl Options {
    /// Sets an option by its name, as used on the command line and in VS Code.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let bad = || format!("invalid value '{value}' for option '{name}'");
        let case = || match value {
            "upper" => Ok(Case::Upper),
            "lower" => Ok(Case::Lower),
            "preserve" => Ok(Case::Preserve),
            _ => Err(bad()),
        };
        let number = |range: Range<u32>| match value.parse::<u32>() {
            Ok(n) if range.contains(&n) => Ok(n),
            _ => Err(bad()),
        };
        let flag = || value.parse::<bool>().map_err(|_| bad());
        match name {
            "line-width" => self.line_width = number(20..1001)?,
            "indent-width" => self.indent_width = number(1..17)?,
            "use-tabs" => self.use_tabs = flag()?,
            "keyword-case" => self.keyword_case = case()?,
            "type-case" => self.type_case = case()?,
            "function-case" => self.function_case = case()?,
            "comma-style" => {
                self.comma_style = match value {
                    "trailing" => CommaStyle::Trailing,
                    "leading" => CommaStyle::Leading,
                    _ => return Err(bad()),
                }
            }
            "break-select" => self.break_select = flag()?,
            "break-from" => self.break_from = flag()?,
            "break-where" => self.break_where = flag()?,
            "break-case" => self.break_case = flag()?,
            "add-as" => self.add_as = flag()?,
            _ => return Err(format!("unknown option '{name}'")),
        }
        Ok(())
    }
}

/// A statement that was left unformatted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// Byte offsets of the unexpected token.
    pub start: usize,
    pub end: usize,
    /// Byte offset of the same token in the formatted text.
    pub formatted_start: usize,
    /// 1-based position; the column counts characters.
    pub line: usize,
    pub column: usize,
    pub message: String,
}

#[derive(Debug)]
pub struct Formatted {
    pub text: String,
    pub problems: Vec<Problem>,
}

/// Formats all statements in `text`.
pub fn format(text: &str, opts: &Options) -> Formatted {
    format_range(text, None, opts)
}

/// Formats the statements that overlap `range` (byte offsets); all others are kept.
pub fn format_range(text: &str, range: Option<Range<usize>>, opts: &Options) -> Formatted {
    let (out, problems) = format_bytes(text.as_bytes(), range, opts);
    // Whole tokens are copied and only ASCII letters change, so this is still UTF-8.
    match String::from_utf8(out) {
        Ok(text) => Formatted { text, problems },
        Err(_) => Formatted { text: text.to_owned(), problems },
    }
}

/// Like `format_range` for text in any encoding that is a superset of ASCII.
pub fn format_bytes(text: &[u8], range: Option<Range<usize>>, opts: &Options) -> (Vec<u8>, Vec<Problem>) {
    let lexed = lexer::lex(text);
    Formatter::new(text, &lexed, range, opts).run()
}

struct Formatter<'a> {
    text: &'a [u8],
    lexed: &'a Lexed,
    range: Option<Range<usize>>,
    opts: &'a Options,
    newline: &'static [u8],
    out: Vec<u8>,
    problems: Vec<Problem>,
    /// Format statements with comments twice.
    settle: bool,
}

impl<'a> Formatter<'a> {
    fn new(text: &'a [u8], lexed: &'a Lexed, range: Option<Range<usize>>, opts: &'a Options) -> Self {
        let newline: &'static [u8] = match text.iter().position(|b| *b == b'\n') {
            Some(i) if i > 0 && text[i - 1] == b'\r' => b"\r\n",
            _ => b"\n",
        };
        let out = Vec::with_capacity(text.len() + text.len() / 4 + 16);
        Formatter { text, lexed, range, opts, newline, out, problems: Vec::new(), settle: true }
    }

    fn is_op(&self, t: &Token, op: &[u8]) -> bool {
        t.kind == Kind::Op && &self.text[t.start as usize..t.end as usize] == op
    }

    fn end_line(&mut self, blank: bool) {
        if self.out.is_empty() {
            return;
        }
        self.out.extend_from_slice(self.newline);
        if blank {
            self.out.extend_from_slice(self.newline);
        }
    }

    fn run(mut self) -> (Vec<u8>, Vec<Problem>) {
        let tokens = &self.lexed.tokens;
        let comments = &self.lexed.comments;
        let src = Source { text: self.text, tokens, comments };
        let mut printer = Printer::default();
        let mut parser = parser::Parser::new(self.text, tokens, comments, self.opts);
        let mut pos = 0;
        let mut previous_multiline = false;
        // Where the previous statement (and its comments) end in the source.
        let mut source_end = 0;
        // Comments before this index belong to previous statements.
        let mut taken = 0;

        while tokens[pos].kind != Kind::Eof {
            let first = &tokens[pos];
            // Statement text, without the comments in front of it.
            let start = self.out.len();
            parser.reset(pos);
            let parsed = self.parse_statement(&mut parser);
            let next = match &parsed {
                Ok(()) => parser.pos,
                Err(_) => self.recover(pos),
            };
            let last = &tokens[next - 1];
            // Comments behind the last token can belong to the statement as well.
            let lead_from = std::mem::replace(&mut taken, last.trail.1.max(last.lead.1));
            if parsed.is_ok() {
                taken = taken.max(parser.taken);
            }
            let end = if taken > last.lead.1 { comments[taken as usize - 1].end } else { last.end } as usize;
            let lead = first.lead.0.max(lead_from)..first.lead.1;
            let lead_start = if lead.is_empty() { first.start } else { comments[lead.start as usize].start } as usize;

            if self.range.as_ref().is_some_and(|r| r.end <= lead_start || r.start >= end) {
                self.out.extend_from_slice(&self.text[source_end..end]);
                source_end = end;
                pos = next;
                previous_multiline = false;
                continue;
            }

            let mut body = Vec::new();
            let mut problem = None;
            match parsed {
                Ok(()) => {
                    let added = parser.cmds.iter().filter(|c| **c == printer::Cmd::As).count();
                    printer.print(&parser.cmds, &src, self.opts, self.newline, &mut body);
                    if !self.same_tokens(&body, pos, next, taken, added) {
                        body.clear();
                        problem = Some((pos, "cannot be formatted safely".to_owned()));
                    } else if self.settle && taken > first.lead.1 {
                        // A comment in an unusual place may have moved to a better one,
                        // which can change the layout. Formatting again settles that.
                        let again = lexer::lex(&body);
                        let mut f = Formatter::new(&body, &again, None, self.opts);
                        f.newline = self.newline;
                        f.settle = false;
                        let (text, problems) = f.run();
                        if problems.is_empty() {
                            body = text;
                        }
                    }
                }
                Err(expected) => {
                    let found = parser.pos.min(next);
                    problem = Some((found, self.describe(found, expected)));
                }
            }
            if problem.is_some() {
                body.extend_from_slice(&self.text[first.start as usize..end]);
            }

            let multiline = body.contains(&b'\n');
            let keep = self.range.is_some();
            if keep {
                // Leave the space between statements alone.
                self.out.extend_from_slice(&self.text[source_end..lead_start]);
            }
            let blank = previous_multiline || multiline;
            self.lead_comments(first, lead, !keep, start > 0 && blank);
            if let Some((at, message)) = problem {
                self.report(at, message, self.out.len() + (tokens[at].start - first.start) as usize);
            }
            self.out.extend_from_slice(&body);
            previous_multiline = multiline;
            source_end = end;
            pos = next;
        }

        let eof = &tokens[pos];
        if self.range.is_some() {
            self.out.extend_from_slice(&self.text[source_end..]);
        } else {
            self.lead_comments(eof, eof.lead.0.max(taken)..eof.lead.1, true, false);
            // Keep a final line break, but do not add one: the text may be a selection.
            while self.out.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
                self.out.pop();
            }
            if self.text.last() == Some(&b'\n') && !self.out.is_empty() {
                self.out.extend_from_slice(self.newline);
            }
        }
        (self.out, self.problems)
    }

    fn parse_statement(&self, p: &mut parser::Parser) -> parser::R {
        let first = &self.lexed.tokens[p.pos];
        if self.is_op(first, b";") {
            p.finish();
            return Ok(());
        }
        if self.is_command(p.pos) {
            return Err("");
        }
        p.statement()?;
        if self.is_op(&self.lexed.tokens[p.pos], b";") {
            p.finish();
        } else if !p.at_statement_end() {
            return Err("end of statement");
        }
        Ok(())
    }

    /// Client commands like `@set x = 1` and dbt's `{{ config(..) }}` are a line of
    /// their own and are not touched.
    fn is_command(&self, pos: usize) -> bool {
        let tokens = &self.lexed.tokens;
        let t = &tokens[pos];
        self.is_op(t, b"@")
            || t.kind == Kind::Word
                && matches!(self.text[t.start as usize], b'{' | b'$')
                && (tokens[pos + 1].newlines > 0 || tokens[pos + 1].kind == Kind::Eof)
    }

    /// Index behind the statement at `pos`, which could not be parsed.
    fn recover(&self, pos: usize) -> usize {
        let tokens = &self.lexed.tokens;
        let line_only = self.is_command(pos);
        let mut i = pos;
        let mut routine = false;
        let mut depth = 0i32;
        loop {
            let t = &tokens[i];
            if t.kind == Kind::Eof || line_only && i > pos && t.newlines > 0 {
                return i;
            }
            // Semicolons inside of routines do not end the statement.
            match t.kw {
                FUNCTION if i - pos < 4 => routine = true,
                BEGIN if routine => depth += 1,
                CASE if routine && tokens[i.max(1) - 1].kw != END => depth += 1,
                END if routine && !matches!(tokens[i + 1].kw, IF | LOOP | WHILE | REPEAT) => depth -= 1,
                _ => {}
            }
            i += 1;
            if self.is_op(t, b";") && depth <= 0 {
                return i;
            }
        }
    }

    /// Comments in front of a statement (or the end), separated from what is before.
    fn lead_comments(&mut self, t: &Token, lead: Range<u32>, separate: bool, force_blank: bool) {
        let comments = &self.lexed.comments[lead.start as usize..lead.end as usize];
        let mut own = true;
        for (i, c) in comments.iter().enumerate() {
            if own && (separate || i > 0) {
                self.end_line(c.blank_before || i == 0 && force_blank);
            }
            self.out.extend_from_slice(&self.text[c.start as usize..c.end as usize]);
            own = c.own;
            if !own {
                self.out.push(b' ');
            }
        }
        if t.kind == Kind::Eof {
            return;
        }
        if comments.is_empty() {
            if separate {
                self.end_line(force_blank || t.newlines > 1);
            }
        } else if own {
            let last = comments[comments.len() - 1].end as usize;
            let gap = self.text[last..t.start as usize].iter().filter(|b| **b == b'\n').count();
            self.end_line(gap > 1);
        }
    }

    /// Checks that `body` consists of the tokens `from..to` and their comments, plus
    /// `added` times the keyword `AS`.
    #[inline(never)]
    fn same_tokens(&self, body: &[u8], from: usize, to: usize, comments_to: u32, added: usize) -> bool {
        let old = &self.lexed.tokens[from..to];
        let new = lexer::lex(body);
        if new.tokens.len() != old.len() + added + 1 {
            return false;
        }
        let mut new_tokens = new.tokens.iter();
        let same = old.iter().all(|a| {
            let Some(mut b) = new_tokens.next() else { return false };
            if b.kw == AS && a.kw != AS {
                match new_tokens.next() {
                    Some(next) => b = next,
                    None => return false,
                }
            }
            let x = &self.text[a.start as usize..a.end as usize];
            let y = &body[b.start as usize..b.end as usize];
            a.kind == b.kind && if a.kind == Kind::Word { x.eq_ignore_ascii_case(y) } else { x == y }
        });
        if !same {
            return false;
        }
        let all = &self.lexed.comments;
        // Comments in front of the first token are written by `lead_comments`.
        let a = old[0].lead.1 as usize;
        let b = (comments_to as usize).max(a);
        let old = &all[a..b];
        if old.len() != new.comments.len() {
            return false;
        }
        if old.is_empty() {
            return true;
        }
        let mut x: Vec<_> = old.iter().map(|c| &self.text[c.start as usize..c.end as usize]).collect();
        let mut y: Vec<_> = new.comments.iter().map(|c| &body[c.start as usize..c.end as usize]).collect();
        x.sort_unstable();
        y.sort_unstable();
        x == y
    }

    fn describe(&self, at: usize, expected: &str) -> String {
        if expected.is_empty() {
            return String::new();
        }
        if expected == parser::TOO_DEEP {
            return expected.to_owned();
        }
        let t = &self.lexed.tokens[at];
        match t.kind {
            Kind::Eof => format!("unexpected end, expected {expected}"),
            Kind::Bad => "unterminated string, name or comment".to_owned(),
            _ => {
                let text = &self.text[t.start as usize..t.end as usize];
                let text = String::from_utf8_lossy(text);
                let short: String = text.chars().take(40).collect();
                format!("unexpected '{short}', expected {expected}")
            }
        }
    }

    fn report(&mut self, at: usize, message: String, formatted_start: usize) {
        if message.is_empty() {
            return;
        }
        let t = &self.lexed.tokens[at];
        let before = &self.text[..t.start as usize];
        let line_start = before.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        self.problems.push(Problem {
            start: t.start as usize,
            end: (t.end as usize).min(t.start as usize + 200),
            formatted_start,
            line: before.iter().filter(|b| **b == b'\n').count() + 1,
            column: before[line_start..].iter().filter(|b| **b & 0xc0 != 0x80).count() + 1,
            message,
        });
    }
}
