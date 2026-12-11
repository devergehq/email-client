//! The one query parser (07 "Parsing"): Gmail's syntax plus Riffle's
//! `account:`, `class:` and `agent:`. Every engine consumes the AST; the Gmail
//! path re-serialises it with only the documented rewrites (`plan.rs`).

use std::fmt;

/// A parse failure, with the byte offset to underline (REQ-SRC-07).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub position: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.message, self.position)
    }
}

/// The value after `op:`.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Word(String),
    Phrase(String),
    /// `from:(alice OR bob)`.
    Group(Box<Node>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    /// Lower-cased operator name, without the colon.
    pub op: Option<String>,
    pub value: Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrStyle {
    /// `a OR b`
    Keyword,
    /// `{a b}`
    Braces,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Node {
    Term(Term),
    Not(Box<Node>),
    And(Vec<Node>),
    Or(Vec<Node>, OrStyle),
    /// Parentheses, kept so the query round-trips as typed.
    Group(Box<Node>),
    /// `a AROUND n b`
    Around(Box<Node>, u32, Box<Node>),
}

impl Node {
    pub fn word(op: Option<&str>, w: &str) -> Node {
        Node::Term(Term { op: op.map(str::to_string), value: Value::Word(w.to_string()) })
    }

    /// The term's operator, if this node is a term.
    pub fn op(&self) -> Option<&str> {
        match self {
            Node::Term(t) => t.op.as_deref(),
            _ => None,
        }
    }

    /// The word or phrase value of a term.
    pub fn text(&self) -> Option<&str> {
        match self {
            Node::Term(Term { value: Value::Word(w) | Value::Phrase(w), .. }) => Some(w),
            _ => None,
        }
    }

    /// Every term in the tree, with whether it sits under a negation.
    pub fn terms(&self) -> Vec<(&Term, bool)> {
        fn walk<'a>(n: &'a Node, neg: bool, out: &mut Vec<(&'a Term, bool)>) {
            match n {
                Node::Term(t) => {
                    out.push((t, neg));
                    if let Value::Group(g) = &t.value {
                        walk(g, neg, out);
                    }
                }
                Node::Not(x) => walk(x, !neg, out),
                Node::And(v) | Node::Or(v, _) => v.iter().for_each(|x| walk(x, neg, out)),
                Node::Group(x) => walk(x, neg, out),
                Node::Around(a, _, b) => {
                    walk(a, neg, out);
                    walk(b, neg, out);
                }
            }
        }
        let mut out = vec![];
        walk(self, false, &mut out);
        out
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Word(w) => f.write_str(w),
            Value::Phrase(p) => write!(f, "\"{p}\""),
            Value::Group(g) => write!(f, "({g})"),
        }
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Node::Term(t) => match &t.op {
                Some(op) => write!(f, "{op}:{}", t.value),
                None => write!(f, "{}", t.value),
            },
            Node::Not(x) => write!(f, "-{x}"),
            Node::And(v) => f.write_str(&v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ")),
            Node::Or(v, OrStyle::Keyword) => f.write_str(&v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" OR ")),
            Node::Or(v, OrStyle::Braces) => write!(f, "{{{}}}", v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" ")),
            Node::Group(x) => write!(f, "({x})"),
            Node::Around(a, n, b) => write!(f, "{a} AROUND {n} {b}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Open(usize),
    Close(usize),
    BraceOpen(usize),
    BraceClose(usize),
    Minus,
    Word(String, usize),
    Phrase(String),
    /// `op:` directly followed by its value.
    Op(String, usize),
}

fn tokenize(s: &str) -> Result<Vec<Tok>, ParseError> {
    let b = s.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        match c {
            b' ' | b'\t' | b'\n' => i += 1,
            b'(' => {
                out.push(Tok::Open(i));
                i += 1
            }
            b')' => {
                out.push(Tok::Close(i));
                i += 1
            }
            b'{' => {
                out.push(Tok::BraceOpen(i));
                i += 1
            }
            b'}' => {
                out.push(Tok::BraceClose(i));
                i += 1
            }
            b'"' => {
                let start = i;
                let Some(end) = s[i + 1..].find('"') else {
                    return Err(ParseError { position: start, message: "unclosed quote".into() });
                };
                out.push(Tok::Phrase(s[i + 1..i + 1 + end].to_string()));
                i += end + 2;
            }
            b'-' if out_allows_minus(&out, s, i) => {
                out.push(Tok::Minus);
                i += 1
            }
            _ => {
                let start = i;
                while i < b.len() && !matches!(b[i], b' ' | b'\t' | b'\n' | b'(' | b')' | b'{' | b'}' | b'"') {
                    if b[i] == b':' {
                        break;
                    }
                    i += 1;
                }
                if i < b.len() && b[i] == b':' && i > start {
                    out.push(Tok::Op(s[start..i].to_ascii_lowercase(), start));
                    i += 1;
                } else if i < b.len() && b[i] == b':' {
                    // A bare ':' is part of a word.
                    i += 1;
                    while i < b.len() && !matches!(b[i], b' ' | b'\t' | b'\n' | b'(' | b')' | b'{' | b'}' | b'"') {
                        i += 1;
                    }
                    out.push(Tok::Word(s[start..i].to_string(), start));
                } else {
                    out.push(Tok::Word(s[start..i].to_string(), start));
                }
            }
        }
    }
    Ok(out)
}

/// `-` is NOT only at the start of a term, not inside a word (`e-mail`).
fn out_allows_minus(_out: &[Tok], s: &str, i: usize) -> bool {
    let prev = s[..i].chars().last();
    prev.is_none_or(|p| p.is_whitespace() || p == '(' || p == '{')
}

struct Parser {
    toks: Vec<Tok>,
    pos: usize,
    len: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn is_kw(&self, kw: &str) -> bool {
        matches!(self.peek(), Some(Tok::Word(w, _)) if w == kw)
    }

    fn or_expr(&mut self, stop: &dyn Fn(&Tok) -> bool) -> Result<Node, ParseError> {
        let mut parts = vec![self.and_expr(stop)?];
        while self.is_kw("OR") {
            self.pos += 1;
            parts.push(self.and_expr(stop)?);
        }
        Ok(if parts.len() == 1 { parts.pop().unwrap() } else { Node::Or(parts, OrStyle::Keyword) })
    }

    fn and_expr(&mut self, stop: &dyn Fn(&Tok) -> bool) -> Result<Node, ParseError> {
        let mut parts = vec![];
        while let Some(t) = self.peek() {
            if stop(t) || self.is_kw("OR") {
                break;
            }
            if self.is_kw("AND") {
                self.pos += 1;
                continue;
            }
            let mut n = self.unary()?;
            if self.is_kw("AROUND") {
                self.pos += 1;
                let dist = match self.peek() {
                    Some(Tok::Word(w, _)) if w.parse::<u32>().is_ok() => {
                        let d = w.parse().unwrap();
                        self.pos += 1;
                        d
                    }
                    _ => 5,
                };
                let rhs = self.unary()?;
                n = Node::Around(Box::new(n), dist, Box::new(rhs));
            }
            parts.push(n);
        }
        if parts.is_empty() {
            let at = match self.peek() {
                Some(Tok::Close(p)) | Some(Tok::BraceClose(p)) | Some(Tok::Open(p)) | Some(Tok::Word(_, p)) => *p,
                _ => self.len,
            };
            return Err(ParseError { position: at, message: "expected a search term".into() });
        }
        Ok(if parts.len() == 1 { parts.pop().unwrap() } else { Node::And(parts) })
    }

    fn unary(&mut self) -> Result<Node, ParseError> {
        match self.peek().cloned() {
            Some(Tok::Minus) => {
                self.pos += 1;
                Ok(Node::Not(Box::new(self.unary()?)))
            }
            Some(Tok::Open(p)) => {
                self.pos += 1;
                let inner = self.or_expr(&|t| matches!(t, Tok::Close(_)))?;
                match self.peek() {
                    Some(Tok::Close(_)) => {
                        self.pos += 1;
                        Ok(Node::Group(Box::new(inner)))
                    }
                    _ => Err(ParseError { position: p, message: "unclosed parenthesis".into() }),
                }
            }
            Some(Tok::BraceOpen(p)) => {
                self.pos += 1;
                let mut parts = vec![];
                loop {
                    match self.peek() {
                        Some(Tok::BraceClose(_)) => {
                            self.pos += 1;
                            break;
                        }
                        None => return Err(ParseError { position: p, message: "unclosed brace".into() }),
                        _ => parts.push(self.unary()?),
                    }
                }
                Ok(Node::Or(parts, OrStyle::Braces))
            }
            Some(Tok::Close(p)) | Some(Tok::BraceClose(p)) => Err(ParseError { position: p, message: "unmatched closing bracket".into() }),
            Some(Tok::Word(w, _)) => {
                self.pos += 1;
                Ok(Node::Term(Term { op: None, value: Value::Word(w) }))
            }
            Some(Tok::Phrase(p)) => {
                self.pos += 1;
                Ok(Node::Term(Term { op: None, value: Value::Phrase(p) }))
            }
            Some(Tok::Op(op, at)) => {
                self.pos += 1;
                let value = match self.peek().cloned() {
                    Some(Tok::Word(w, _)) => {
                        self.pos += 1;
                        Value::Word(w)
                    }
                    Some(Tok::Phrase(p)) => {
                        self.pos += 1;
                        Value::Phrase(p)
                    }
                    Some(Tok::Open(p)) => {
                        self.pos += 1;
                        let inner = self.or_expr(&|t| matches!(t, Tok::Close(_)))?;
                        match self.peek() {
                            Some(Tok::Close(_)) => {
                                self.pos += 1;
                                Value::Group(Box::new(inner))
                            }
                            _ => return Err(ParseError { position: p, message: "unclosed parenthesis".into() }),
                        }
                    }
                    _ => return Err(ParseError { position: at + op.len(), message: format!("{op}: needs a value") }),
                };
                Ok(Node::Term(Term { op: Some(op), value }))
            }
            None => Err(ParseError { position: self.len, message: "expected a search term".into() }),
        }
    }
}

/// Parse a query. `Ok(None)` for an empty query.
pub fn parse(s: &str) -> Result<Option<Node>, ParseError> {
    let toks = tokenize(s)?;
    if toks.is_empty() {
        return Ok(None);
    }
    let mut p = Parser { toks, pos: 0, len: s.len() };
    let n = p.or_expr(&|_| false)?;
    if let Some(t) = p.peek() {
        let at = match t {
            Tok::Close(x) | Tok::BraceClose(x) | Tok::Open(x) | Tok::BraceOpen(x) | Tok::Word(_, x) | Tok::Op(_, x) => *x,
            _ => s.len(),
        };
        return Err(ParseError { position: at, message: "unexpected token".into() });
    }
    Ok(Some(n))
}

/// Remove every term for which `drop` is true, simplifying what is left.
/// Returns `None` when nothing remains.
pub fn without(n: &Node, drop: &dyn Fn(&Term) -> bool) -> Option<Node> {
    match n {
        Node::Term(t) => {
            if drop(t) {
                None
            } else {
                Some(n.clone())
            }
        }
        Node::Not(x) => without(x, drop).map(|x| Node::Not(Box::new(x))),
        Node::Group(x) => without(x, drop).map(|x| match x {
            Node::Term(_) => x,
            other => Node::Group(Box::new(other)),
        }),
        Node::And(v) => {
            let mut v: Vec<Node> = v.iter().filter_map(|x| without(x, drop)).collect();
            match v.len() {
                0 => None,
                1 => v.pop(),
                _ => Some(Node::And(v)),
            }
        }
        Node::Or(v, style) => {
            let mut v: Vec<Node> = v.iter().filter_map(|x| without(x, drop)).collect();
            match v.len() {
                0 => None,
                1 => v.pop(),
                _ => Some(Node::Or(v, *style)),
            }
        }
        Node::Around(a, d, b) => match (without(a, drop), without(b, drop)) {
            (Some(a), Some(b)) => Some(Node::Around(Box::new(a), *d, Box::new(b))),
            (Some(x), None) | (None, Some(x)) => Some(x),
            (None, None) => None,
        },
    }
}

/// Replace terms with `f(term)`; `None` keeps the term.
pub fn map_terms(n: &Node, f: &dyn Fn(&Term) -> Option<Node>) -> Node {
    match n {
        Node::Term(t) => f(t).unwrap_or_else(|| n.clone()),
        Node::Not(x) => Node::Not(Box::new(map_terms(x, f))),
        Node::Group(x) => Node::Group(Box::new(map_terms(x, f))),
        Node::And(v) => Node::And(v.iter().map(|x| map_terms(x, f)).collect()),
        Node::Or(v, s) => Node::Or(v.iter().map(|x| map_terms(x, f)).collect(), *s),
        Node::Around(a, d, b) => Node::Around(Box::new(map_terms(a, f)), *d, Box::new(map_terms(b, f))),
    }
}
