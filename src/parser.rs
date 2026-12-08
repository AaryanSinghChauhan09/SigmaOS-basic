//! Parser: tokens → statement/expression AST for SigmaOS-basic.
//!
//! Line-oriented: [`parse_source`] splits on newlines, extracts an
//! optional leading line number, lexes each line, and parses one
//! statement per line. `IF .. THEN .. [ELSE ..]` carries a nested
//! single statement; `FOR`/`NEXT` and `WHILE`/`WEND` stay flat markers —
//! the compiler pairs them into jump targets.

use crate::lexer::{lex_line, Tok};
use thiserror::Error;

/// Errors produced while parsing.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("lex error on line {line}: {msg}")]
    Lex { line: usize, msg: String },
    #[error("parse error on line {line}: {msg}")]
    Syntax { line: usize, msg: String },
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

/// Binary operators (comparison included).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    And,
    Or,
}

/// Expression AST.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Num(f64),
    Str(String),
    Var(String),
    Unary(UnOp, Box<Expr>),
    Binary(BinOp, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

/// Statement AST. Block structure is implicit: `For`/`Next` and
/// `While`/`Wend` are flat markers paired by the compiler.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// Empty or `REM` line — no-op.
    Nop,
    Let {
        var: String,
        expr: Expr,
    },
    /// `PRINT a, b, "x"` — comma-separated items.
    Print(Vec<Expr>),
    /// `INPUT "prompt", VAR` or `INPUT VAR`.
    Input {
        prompt: Option<String>,
        var: String,
    },
    /// `IF cond THEN stmt [ELSE stmt]` (single nested statement each side).
    If {
        cond: Expr,
        then: Box<Stmt>,
        els: Option<Box<Stmt>>,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        step: Expr,
    },
    Next {
        var: Option<String>,
    },
    While {
        cond: Expr,
    },
    Wend,
    Goto(i64),
    Gosub(i64),
    Return,
    End,
}

/// One parsed source line.
#[derive(Debug, Clone)]
pub struct Line {
    /// Optional leading line number (classic BASIC).
    pub num: Option<i64>,
    pub stmt: Stmt,
}

/// Parse a whole program. Blank lines become `Nop` (they still occupy a
/// pc slot so `GOTO` targets stay stable).
pub fn parse_source(src: &str) -> Result<Vec<Line>, ParseError> {
    let mut out = Vec::new();
    for (idx, raw) in src.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            out.push(Line {
                num: None,
                stmt: Stmt::Nop,
            });
            continue;
        }
        // optional leading line number
        let (num, rest) = split_line_number(trimmed);
        let toks = lex_line(rest).map_err(|e| ParseError::Lex {
            line: line_no,
            msg: e.to_string(),
        })?;
        let mut p = P {
            toks,
            pos: 0,
            line: line_no,
        };
        let stmt = parse_stmt(&mut p)?;
        if !p.at_end() {
            return Err(ParseError::Syntax {
                line: line_no,
                msg: "unexpected trailing tokens".into(),
            });
        }
        out.push(Line { num, stmt });
    }
    Ok(out)
}

fn split_line_number(s: &str) -> (Option<i64>, &str) {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0 && i < bytes.len() && bytes[i] == b' ' {
        if let Ok(n) = s[..i].parse::<i64>() {
            return (Some(n), s[i..].trim_start());
        }
    }
    (None, s)
}

// ── statement parser ────────────────────────────────────────────────

pub(crate) struct P {
    toks: Vec<Tok>,
    pos: usize,
    line: usize,
}

impl P {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    fn at_kw(&self, kw: &str) -> bool {
        matches!(self.peek(), Some(Tok::Ident(s)) if s == kw)
    }
    fn eat_kw(&mut self, kw: &str) -> bool {
        if self.at_kw(kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn err<T>(&self, msg: &str) -> Result<T, ParseError> {
        Err(ParseError::Syntax {
            line: self.line,
            msg: msg.into(),
        })
    }
    fn expect_op(&mut self, op: &str) -> Result<(), ParseError> {
        match self.next() {
            Some(Tok::Op(o)) if o == op => Ok(()),
            _ => self.err(&format!("expected '{op}'")),
        }
    }
    fn expect_ident(&mut self) -> Result<String, ParseError> {
        match self.next() {
            Some(Tok::Ident(s)) => Ok(s),
            _ => self.err("expected identifier"),
        }
    }
    fn at_end(&self) -> bool {
        self.pos >= self.toks.len()
    }
}

fn parse_stmt(p: &mut P) -> Result<Stmt, ParseError> {
    if p.at_end() {
        return Ok(Stmt::Nop);
    }
    // REM takes the whole line as comment.
    if p.at_kw("REM") {
        p.pos = p.toks.len();
        return Ok(Stmt::Nop);
    }
    // Optional LET.
    p.eat_kw("LET");
    let first = match p.peek() {
        Some(Tok::Ident(s)) => s.clone(),
        _ => return p.err("expected statement"),
    };
    match first.as_str() {
        "PRINT" => {
            p.next();
            let mut items = Vec::new();
            if !p.at_end() {
                loop {
                    items.push(parse_expr(p)?);
                    match p.peek() {
                        Some(Tok::Op(",")) => {
                            p.next();
                        }
                        Some(Tok::Op(";")) => {
                            p.next();
                        }
                        _ => break,
                    }
                }
            }
            Ok(Stmt::Print(items))
        }
        "INPUT" => {
            p.next();
            let prompt = match p.peek() {
                Some(Tok::Str(s)) => {
                    let s = s.clone();
                    p.next();
                    if matches!(p.peek(), Some(Tok::Op(","))) {
                        p.next();
                    }
                    Some(s)
                }
                _ => None,
            };
            let var = p.expect_ident()?;
            Ok(Stmt::Input { prompt, var })
        }
        "IF" => {
            p.next();
            let cond = parse_expr(p)?;
            if !p.eat_kw("THEN") {
                return p.err("expected THEN");
            }
            let then = parse_inline_stmt(p)?;
            let els = if p.eat_kw("ELSE") {
                Some(Box::new(parse_inline_stmt(p)?))
            } else {
                None
            };
            Ok(Stmt::If {
                cond,
                then: Box::new(then),
                els,
            })
        }
        "FOR" => {
            p.next();
            let var = p.expect_ident()?;
            p.expect_op("=")?;
            let start = parse_expr(p)?;
            p.expect_kw("TO")?;
            let end = parse_expr(p)?;
            let step = if p.eat_kw("STEP") {
                parse_expr(p)?
            } else {
                Expr::Num(1.0)
            };
            Ok(Stmt::For {
                var,
                start,
                end,
                step,
            })
        }
        "NEXT" => {
            p.next();
            let var = if matches!(p.peek(), Some(Tok::Ident(_))) {
                Some(p.expect_ident()?)
            } else {
                None
            };
            Ok(Stmt::Next { var })
        }
        "WHILE" => {
            p.next();
            Ok(Stmt::While {
                cond: parse_expr(p)?,
            })
        }
        "WEND" => {
            p.next();
            Ok(Stmt::Wend)
        }
        "GOTO" => {
            p.next();
            Ok(Stmt::Goto(parse_line_ref(p)?))
        }
        "GOSUB" => {
            p.next();
            Ok(Stmt::Gosub(parse_line_ref(p)?))
        }
        "RETURN" => {
            p.next();
            Ok(Stmt::Return)
        }
        "END" => {
            p.next();
            Ok(Stmt::End)
        }
        _ => {
            // LET var = expr  (LET keyword already optional-consumed;
            // `first` is the variable name — consume it now)
            p.next();
            if matches!(p.peek(), Some(Tok::Op("="))) {
                p.next();
                return Ok(Stmt::Let {
                    var: first,
                    expr: parse_expr(p)?,
                });
            }
            p.err(&format!("unknown statement: {first}"))
        }
    }
}

impl P {
    fn expect_kw(&mut self, kw: &str) -> Result<(), ParseError> {
        if self.eat_kw(kw) {
            Ok(())
        } else {
            self.err(&format!("expected {kw}"))
        }
    }
}

/// Parse a statement that appears inline after THEN/ELSE. Only simple
/// one-line statements are allowed (no FOR/WHILE/IF nesting inline).
fn parse_inline_stmt(p: &mut P) -> Result<Stmt, ParseError> {
    // Reuse the token stream from current position by building a
    // sub-parser over remaining tokens is complex; instead handle the
    // common inline forms directly.
    if p.at_end() {
        return p.err("expected statement after THEN/ELSE");
    }
    let first = match p.peek() {
        Some(Tok::Ident(s)) => s.clone(),
        _ => return p.err("expected statement"),
    };
    match first.as_str() {
        "PRINT" => {
            p.next();
            let mut items = Vec::new();
            if !p.at_end() {
                loop {
                    items.push(parse_expr(p)?);
                    match p.peek() {
                        Some(Tok::Op(",")) | Some(Tok::Op(";")) => {
                            p.next();
                        }
                        _ => break,
                    }
                }
            }
            Ok(Stmt::Print(items))
        }
        "LET" => {
            p.next();
            let var = p.expect_ident()?;
            p.expect_op("=")?;
            Ok(Stmt::Let {
                var,
                expr: parse_expr(p)?,
            })
        }
        "GOTO" => {
            p.next();
            Ok(Stmt::Goto(parse_line_ref(p)?))
        }
        "GOSUB" => {
            p.next();
            Ok(Stmt::Gosub(parse_line_ref(p)?))
        }
        _ => {
            // bare `var = expr` or unknown
            if p.at_kw("END") {
                p.next();
                return Ok(Stmt::End);
            }
            // try LET-style assignment: Ident = expr
            let var = first;
            p.next();
            if matches!(p.peek(), Some(Tok::Op("="))) {
                p.next();
                return Ok(Stmt::Let {
                    var,
                    expr: parse_expr(p)?,
                });
            }
            p.err(&format!("unsupported inline statement: {var}"))
        }
    }
}

fn parse_line_ref(p: &mut P) -> Result<i64, ParseError> {
    match p.next() {
        Some(Tok::Num(n)) if n.fract() == 0.0 => Ok(n as i64),
        Some(Tok::Ident(s)) => s.parse::<i64>().map_err(|_| ParseError::Syntax {
            line: p.line,
            msg: format!("bad line reference: {s}"),
        }),
        _ => p.err("expected line number"),
    }
}

// ── expression parser (precedence climbing) ─────────────────────────

pub(crate) fn parse_expr(p: &mut P) -> Result<Expr, ParseError> {
    parse_or(p)
}

fn parse_or(p: &mut P) -> Result<Expr, ParseError> {
    let mut lhs = parse_and(p)?;
    while p.eat_kw("OR") {
        let rhs = parse_and(p)?;
        lhs = Expr::Binary(BinOp::Or, Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_and(p: &mut P) -> Result<Expr, ParseError> {
    let mut lhs = parse_not(p)?;
    while p.eat_kw("AND") {
        let rhs = parse_not(p)?;
        lhs = Expr::Binary(BinOp::And, Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_not(p: &mut P) -> Result<Expr, ParseError> {
    if p.eat_kw("NOT") {
        return Ok(Expr::Unary(UnOp::Not, Box::new(parse_not(p)?)));
    }
    parse_cmp(p)
}

fn parse_cmp(p: &mut P) -> Result<Expr, ParseError> {
    let lhs = parse_add(p)?;
    let op = match p.peek() {
        Some(Tok::Op("=")) => Some(BinOp::Eq),
        Some(Tok::Op("<>")) => Some(BinOp::Ne),
        Some(Tok::Op("<")) => Some(BinOp::Lt),
        Some(Tok::Op("<=")) => Some(BinOp::Le),
        Some(Tok::Op(">")) => Some(BinOp::Gt),
        Some(Tok::Op(">=")) => Some(BinOp::Ge),
        _ => None,
    };
    match op {
        Some(op) => {
            p.next();
            let rhs = parse_add(p)?;
            Ok(Expr::Binary(op, Box::new(lhs), Box::new(rhs)))
        }
        None => Ok(lhs),
    }
}

fn parse_add(p: &mut P) -> Result<Expr, ParseError> {
    let mut lhs = parse_mul(p)?;
    loop {
        let op = match p.peek() {
            Some(Tok::Op("+")) => BinOp::Add,
            Some(Tok::Op("-")) => BinOp::Sub,
            _ => break,
        };
        p.next();
        let rhs = parse_mul(p)?;
        lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_mul(p: &mut P) -> Result<Expr, ParseError> {
    let mut lhs = parse_unary(p)?;
    loop {
        let op = match p.peek() {
            Some(Tok::Op("*")) => BinOp::Mul,
            Some(Tok::Op("/")) => BinOp::Div,
            _ => break,
        };
        p.next();
        let rhs = parse_unary(p)?;
        lhs = Expr::Binary(op, Box::new(lhs), Box::new(rhs));
    }
    Ok(lhs)
}

fn parse_unary(p: &mut P) -> Result<Expr, ParseError> {
    if matches!(p.peek(), Some(Tok::Op("-"))) {
        p.next();
        return Ok(Expr::Unary(UnOp::Neg, Box::new(parse_unary(p)?)));
    }
    parse_pow(p)
}

fn parse_pow(p: &mut P) -> Result<Expr, ParseError> {
    let base = parse_atom(p)?;
    if matches!(p.peek(), Some(Tok::Op("^"))) {
        p.next();
        // right-associative
        let exp = parse_unary(p)?;
        return Ok(Expr::Binary(BinOp::Pow, Box::new(base), Box::new(exp)));
    }
    Ok(base)
}

fn parse_atom(p: &mut P) -> Result<Expr, ParseError> {
    match p.next() {
        Some(Tok::Num(n)) => Ok(Expr::Num(n)),
        Some(Tok::Str(s)) => Ok(Expr::Str(s)),
        Some(Tok::Op("(")) => {
            let e = parse_expr(p)?;
            p.expect_op(")")?;
            Ok(e)
        }
        Some(Tok::Ident(s)) => {
            // function call?
            if matches!(p.peek(), Some(Tok::Op("("))) {
                p.next();
                let mut args = Vec::new();
                if !matches!(p.peek(), Some(Tok::Op(")"))) {
                    loop {
                        args.push(parse_expr(p)?);
                        match p.peek() {
                            Some(Tok::Op(",")) => {
                                p.next();
                            }
                            _ => break,
                        }
                    }
                }
                p.expect_op(")")?;
                Ok(Expr::Call(s, args))
            } else {
                Ok(Expr::Var(s))
            }
        }
        _ => p.err("expected expression"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_let_and_print_aaa() {
        // Arrange
        let src = "10 LET X = 1 + 2 * 3\n20 PRINT \"X =\", X\n30 END";
        // Act
        let lines = parse_source(src).unwrap();
        // Assert
        assert_eq!(lines[0].num, Some(10));
        match &lines[0].stmt {
            Stmt::Let { var, expr } => {
                assert_eq!(var, "X");
                assert!(matches!(expr, Expr::Binary(BinOp::Add, _, _)));
            }
            other => panic!("expected LET, got {other:?}"),
        }
        assert!(matches!(lines[2].stmt, Stmt::End));
    }

    #[test]
    fn precedence_mul_before_add_aaa() {
        // Arrange + Act
        let lines = parse_source("LET X = 1 + 2 * 3").unwrap();
        // Assert — top node is Add
        match &lines[0].stmt {
            Stmt::Let {
                expr: Expr::Binary(BinOp::Add, _, _),
                ..
            } => {}
            other => panic!("bad precedence: {other:?}"),
        }
    }

    #[test]
    fn if_then_else_parses_aaa() {
        // Arrange + Act
        let lines = parse_source("IF X > 0 THEN PRINT \"pos\" ELSE PRINT \"neg\"").unwrap();
        // Assert
        match &lines[0].stmt {
            Stmt::If { cond, then, els } => {
                assert!(matches!(cond, Expr::Binary(BinOp::Gt, _, _)));
                assert!(matches!(**then, Stmt::Print(_)));
                assert!(els.is_some());
            }
            other => panic!("expected IF, got {other:?}"),
        }
    }

    #[test]
    fn rem_and_blank_are_nop_aaa() {
        // Arrange + Act
        let lines = parse_source("REM comment\n\nPRINT 1").unwrap();
        // Assert
        assert!(matches!(lines[0].stmt, Stmt::Nop));
        assert!(matches!(lines[1].stmt, Stmt::Nop));
        assert!(matches!(lines[2].stmt, Stmt::Print(_)));
    }

    #[test]
    fn syntax_error_reports_line_aaa() {
        // Arrange + Act + Assert
        let err = parse_source("PRINT 1\nBOGUS").unwrap_err();
        assert!(matches!(err, ParseError::Syntax { line: 2, .. }));
    }
}
