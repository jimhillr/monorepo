//! Which arguments (`$name`) a message needs, including those of the
//! messages it refers to.

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast::{
    CallArguments, Entry, Expression, InlineExpression, Pattern, PatternElement, Resource,
};

/// What one pattern uses.
#[derive(Debug, Default)]
struct Uses<'a> {
    args: BTreeSet<&'a str>,
    /// Messages (`other`) and terms (`-other`) it refers to.
    refs: BTreeSet<String>,
}

/// The arguments of each message of `file`, by id.
///
/// # Errors
///
/// Lists each reference to a message or term that isn't in the file.
pub fn of_messages<'a>(
    file: &'a Resource<&'a str>,
) -> Result<BTreeMap<&'a str, BTreeSet<&'a str>>, Vec<String>> {
    let mut all = BTreeMap::new();
    let mut ids = Vec::new();
    for entry in &file.body {
        match entry {
            Entry::Message(message) => {
                ids.push(message.id.name);
                let own = message.value.as_ref();
                let own = own.map_or_else(Uses::default, in_pattern);
                all.insert(message.id.name.to_string(), own);
            }
            Entry::Term(term) => {
                all.insert(format!("-{}", term.id.name), in_pattern(&term.value));
            }
            _ => {}
        }
    }
    let missing: Vec<String> = all
        .iter()
        .flat_map(|(id, used)| used.refs.iter().map(move |to| (id, to)))
        .filter(|(_, to)| !all.contains_key(*to))
        .map(|(id, to)| format!("{id} refers to {to}, which isn't in this file"))
        .collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    Ok(ids.into_iter().map(|id| (id, reach(id, &all))).collect())
}

/// The arguments `id` uses itself or through the messages it refers to. A
/// term gets no arguments from the message around it, so its own don't
/// count.
fn reach<'a>(id: &str, uses: &BTreeMap<String, Uses<'a>>) -> BTreeSet<&'a str> {
    let mut args = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut next = vec![id.to_string()];
    while let Some(id) = next.pop() {
        if id.starts_with('-') || !seen.insert(id.clone()) {
            continue;
        }
        if let Some(used) = uses.get(&id) {
            args.extend(&used.args);
            next.extend(used.refs.iter().cloned());
        }
    }
    args
}

fn in_pattern<'a>(pattern: &Pattern<&'a str>) -> Uses<'a> {
    let mut uses = Uses::default();
    walk_pattern(pattern, &mut uses);
    uses
}

fn walk_pattern<'a>(pattern: &Pattern<&'a str>, uses: &mut Uses<'a>) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            walk_expression(expression, uses);
        }
    }
}

fn walk_expression<'a>(expression: &Expression<&'a str>, uses: &mut Uses<'a>) {
    match expression {
        Expression::Inline(inline) => walk_inline(inline, uses),
        Expression::Select { selector, variants } => {
            walk_inline(selector, uses);
            for variant in variants {
                walk_pattern(&variant.value, uses);
            }
        }
    }
}

fn walk_inline<'a>(inline: &InlineExpression<&'a str>, uses: &mut Uses<'a>) {
    match inline {
        InlineExpression::VariableReference { id } => {
            uses.args.insert(id.name);
        }
        InlineExpression::MessageReference { id, .. } => {
            uses.refs.insert(id.name.to_string());
        }
        InlineExpression::TermReference { id, arguments, .. } => {
            uses.refs.insert(format!("-{}", id.name));
            if let Some(arguments) = arguments {
                walk_call(arguments, uses);
            }
        }
        InlineExpression::FunctionReference { arguments, .. } => walk_call(arguments, uses),
        InlineExpression::Placeable { expression } => walk_expression(expression, uses),
        InlineExpression::StringLiteral { .. } | InlineExpression::NumberLiteral { .. } => {}
    }
}

fn walk_call<'a>(call: &CallArguments<&'a str>, uses: &mut Uses<'a>) {
    let named = call.named.iter().map(|arg| &arg.value);
    for value in call.positional.iter().chain(named) {
        walk_inline(value, uses);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(ftl: &str, id: &str) -> Result<Vec<String>, Vec<String>> {
        let file = fluent_syntax::parser::parse(ftl).unwrap();
        of_messages(&file).map(|all| all[id].iter().map(ToString::to_string).collect())
    }

    #[test]
    fn finds_arguments_everywhere_a_message_can_use_them() {
        let ftl = "\
all = { $plain } { NUMBER($digits, minimumFractionDigits: 1) } { -brand(case: \"x\") }
    { $count ->
        [one] { $inner }
       *[other] { { $nested } }
    }
-brand = Bear Down { $case }
";
        assert_eq!(
            args(ftl, "all").unwrap(),
            ["count", "digits", "inner", "nested", "plain"]
        );
    }

    #[test]
    fn a_message_needs_what_the_ones_it_refers_to_need() {
        let ftl = "a = { b }\nb = { c } { $two }\nc = { a } { $three }\n";
        assert_eq!(args(ftl, "a").unwrap(), ["three", "two"]);
    }

    #[test]
    fn a_reference_outside_the_file_is_reported() {
        let missing = args("a = { b } { -c }\n", "a").unwrap_err();
        assert_eq!(
            missing,
            [
                "a refers to -c, which isn't in this file",
                "a refers to b, which isn't in this file"
            ]
        );
    }
}
