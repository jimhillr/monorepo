//! A small SPDX license expression reader: `MIT OR Apache-2.0`,
//! `(MIT OR Apache-2.0) AND Unicode-3.0`, `Apache-2.0 WITH LLVM-exception`,
//! and the old `MIT/Apache-2.0` form crates.io still carries.
//!
//! [`cheapest`] answers "may we use this, and what do we owe?": an `OR`
//! takes the allowed branch that owes the least, an `AND` owes everything
//! its parts owe, and `X WITH exception` is allowed when the whole
//! expression or plain `X` is (an exception only adds permissions).

use super::policy::Owes;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Id(String),
    With(String, String),
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
}

/// Parses an expression, or `None` when it isn't one (`SEE LICENSE IN x`,
/// `UNLICENSED`, empty).
pub fn parse(text: &str) -> Option<Expr> {
    let spaced = text
        .replace('/', " OR ")
        .replace('(', " ( ")
        .replace(')', " ) ");
    let tokens: Vec<&str> = spaced.split_whitespace().collect();
    let mut pos = 0;
    let expr = or(&tokens, &mut pos)?;
    (pos == tokens.len()).then_some(expr)
}

fn or(t: &[&str], pos: &mut usize) -> Option<Expr> {
    let mut left = and(t, pos)?;
    while t.get(*pos).is_some_and(|w| w.eq_ignore_ascii_case("OR")) {
        *pos += 1;
        left = Expr::Or(Box::new(left), Box::new(and(t, pos)?));
    }
    Some(left)
}

fn and(t: &[&str], pos: &mut usize) -> Option<Expr> {
    let mut left = with(t, pos)?;
    while t.get(*pos).is_some_and(|w| w.eq_ignore_ascii_case("AND")) {
        *pos += 1;
        left = Expr::And(Box::new(left), Box::new(with(t, pos)?));
    }
    Some(left)
}

fn with(t: &[&str], pos: &mut usize) -> Option<Expr> {
    let word = *t.get(*pos)?;
    *pos += 1;
    if word == "(" {
        let inner = or(t, pos)?;
        if t.get(*pos) != Some(&")") {
            return None;
        }
        *pos += 1;
        return Some(inner);
    }
    if !is_id(word) {
        return None;
    }
    if t.get(*pos).is_some_and(|w| w.eq_ignore_ascii_case("WITH")) {
        let exception = *t.get(*pos + 1)?;
        if !is_id(exception) {
            return None;
        }
        *pos += 2;
        return Some(Expr::With(word.to_string(), exception.to_string()));
    }
    Some(Expr::Id(word.to_string()))
}

fn is_id(word: &str) -> bool {
    !word.is_empty()
        && !["AND", "OR", "WITH", "(", ")"]
            .iter()
            .any(|k| word.eq_ignore_ascii_case(k))
        && word
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '+' | ':'))
        && !word.eq_ignore_ascii_case("UNLICENSED")
}

/// What the expression owes under the cheapest allowed reading, or `None`
/// when no reading is allowed. `owes` looks one license id up in the policy.
pub fn cheapest(expr: &Expr, owes: &dyn Fn(&str) -> Option<Owes>) -> Option<Owes> {
    match expr {
        Expr::Id(id) => owes(id),
        Expr::With(id, exception) => owes(&format!("{id} WITH {exception}")).or_else(|| owes(id)),
        Expr::And(a, b) => Some(cheapest(a, owes)?.max(cheapest(b, owes)?)),
        Expr::Or(a, b) => match (cheapest(a, owes), cheapest(b, owes)) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        },
    }
}
