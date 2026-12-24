//! Messages simple enough to write out as Rust: words and arguments, with no
//! choice to make. An app whose messages are all like that needs no Fluent
//! code in its download.

use std::collections::BTreeMap;

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement, Resource};
use fluent_syntax::unicode::unescape_unicode_to_string;

/// A piece of a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// Words.
    Text(String),
    /// An argument's value.
    Arg(String),
}

/// The texts of a file: `id` for a message, `-id` for a term.
pub type Patterns<'a> = BTreeMap<String, &'a Pattern<&'a str>>;

/// The [`Patterns`] of `file`.
pub fn patterns<'a>(file: &'a Resource<&'a str>) -> Patterns<'a> {
    let pattern = |entry: &'a Entry<&'a str>| match entry {
        Entry::Message(message) => {
            let value = message.value.as_ref()?;
            Some((message.id.name.to_string(), value))
        }
        Entry::Term(term) => Some((format!("-{}", term.id.name), &term.value)),
        _ => None,
    };
    file.body.iter().filter_map(pattern).collect()
}

/// `id` as parts, with what it refers to written out, or `None` when it
/// needs Fluent: it picks a variant, calls a function, refers to itself or
/// passes a term arguments.
pub fn of(id: &str, patterns: &Patterns) -> Option<Vec<Part>> {
    let mut parts = Vec::new();
    add(id, patterns, &mut Vec::new(), &mut parts)?;
    Some(parts)
}

/// Adds the parts of `id` to `parts`. `inside` holds the ids being written
/// out around it.
fn add(
    id: &str,
    patterns: &Patterns,
    inside: &mut Vec<String>,
    parts: &mut Vec<Part>,
) -> Option<()> {
    if inside.iter().any(|outer| outer == id) {
        return None;
    }
    inside.push(id.to_string());
    for element in &patterns.get(id)?.elements {
        match element {
            PatternElement::TextElement { value } => push_text(parts, value),
            PatternElement::Placeable { expression } => {
                add_expression(expression, patterns, inside, parts)?;
            }
        }
    }
    inside.pop();
    Some(())
}

fn add_expression(
    expression: &Expression<&str>,
    patterns: &Patterns,
    inside: &mut Vec<String>,
    parts: &mut Vec<Part>,
) -> Option<()> {
    let Expression::Inline(inline) = expression else {
        return None;
    };
    match inline {
        InlineExpression::StringLiteral { value } => {
            push_text(parts, &unescape_unicode_to_string(value));
        }
        // A term can't see the arguments of the message around it.
        InlineExpression::VariableReference { id }
            if !inside.iter().any(|outer| outer.starts_with('-')) =>
        {
            parts.push(Part::Arg(id.name.to_string()));
        }
        InlineExpression::MessageReference {
            id,
            attribute: None,
        } => add(id.name, patterns, inside, parts)?,
        InlineExpression::TermReference {
            id,
            attribute: None,
            arguments: None,
        } => add(&format!("-{}", id.name), patterns, inside, parts)?,
        InlineExpression::Placeable { expression } => {
            add_expression(expression, patterns, inside, parts)?;
        }
        _ => return None,
    }
    Some(())
}

/// Adds words, joined to the words before them.
fn push_text(parts: &mut Vec<Part>, text: &str) {
    if let Some(Part::Text(last)) = parts.last_mut() {
        last.push_str(text);
    } else {
        parts.push(Part::Text(text.to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts(ftl: &str) -> Option<Vec<Part>> {
        let file = fluent_syntax::parser::parse(ftl).unwrap();
        of("a", &patterns(&file))
    }

    fn text(words: &str) -> Part {
        Part::Text(words.into())
    }

    #[test]
    fn words_and_arguments_are_written_out() {
        let ftl =
            "a = {\"<b>\"}Hi{\"\\u0021\"} { $name }, { b } { -c }\nb = from { $us }\n-c = Bears\n";
        assert_eq!(
            parts(ftl).unwrap(),
            [
                text("<b>Hi! "),
                Part::Arg("name".into()),
                text(", from "),
                Part::Arg("us".into()),
                text(" Bears"),
            ]
        );
    }

    #[test]
    fn lines_are_kept_without_their_indent() {
        assert_eq!(
            parts("a =\n    One\n    two\n").unwrap(),
            [text("One\ntwo")]
        );
    }

    #[test]
    fn a_message_with_a_choice_a_call_or_a_loop_needs_fluent() {
        for ftl in [
            "a = { $n ->\n    [one] One\n   *[other] Many\n }\n",
            "a = { NUMBER($n) }\n",
            "a = { b }\nb = { a }\n",
            "a = { -t(case: \"x\") }\n-t = T\n",
            "a = { -t }\n-t = { $case }\n",
        ] {
            assert_eq!(parts(ftl), None, "{ftl}");
        }
    }
}
