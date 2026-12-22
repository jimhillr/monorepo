//! Reading Fluent files with `fluent-syntax`: what each message uses
//! (variables, plural selectors) and the hash of its `en-US` text that
//! review files and translated pages record.

use std::collections::{BTreeMap, BTreeSet};

use fluent_syntax::ast::{
    CallArguments, Entry, Expression, InlineExpression, Message, Pattern, PatternElement, Resource,
    VariantKey,
};
use fluent_syntax::{parser, serializer};

/// The CLDR plural category names a variant key can use.
pub const PLURAL_KEYS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];

/// What one message needs.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MessageInfo {
    /// Variables (`$name`) used in the value and attributes.
    pub vars: BTreeSet<String>,
    /// The keys of each select that picks by plural category: one set per
    /// select, holding its identifier keys (the default counts as `other`).
    pub plurals: Vec<BTreeSet<String>>,
    /// [`hash`] of the message as written, comment left out.
    pub hash: String,
}

/// A Fluent file that didn't parse: one line per error.
pub type ParseErrors = Vec<String>;

/// Parses `text`, or returns each error with its line number.
pub fn parse(text: &str) -> Result<Resource<&str>, ParseErrors> {
    parser::parse(text).map_err(|(_, errors)| {
        errors
            .iter()
            .map(|e| {
                let line = text[..e.pos.start.min(text.len())].lines().count().max(1);
                format!("line {line}: {:?}", e.kind)
            })
            .collect()
    })
}

/// The messages of a parsed file, by id. Terms and comments are left out.
pub fn messages(resource: &Resource<&str>) -> BTreeMap<String, MessageInfo> {
    resource
        .body
        .iter()
        .filter_map(|entry| match entry {
            Entry::Message(m) => Some((m.id.name.to_string(), info(m))),
            _ => None,
        })
        .collect()
}

fn info(message: &Message<&str>) -> MessageInfo {
    let mut out = MessageInfo {
        hash: hash(message),
        ..MessageInfo::default()
    };
    if let Some(value) = &message.value {
        walk_pattern(value, &mut out);
    }
    for attribute in &message.attributes {
        walk_pattern(&attribute.value, &mut out);
    }
    out
}

/// The first 16 hex digits of the SHA-256 of the message serialized on its
/// own, without its comment, so a reformatted file keeps its hashes.
pub fn hash(message: &Message<&str>) -> String {
    let alone = Resource {
        body: vec![Entry::Message(Message {
            comment: None,
            ..message.clone()
        })],
    };
    short_hash(serializer::serialize(&alone).as_bytes())
}

/// The first 16 hex digits of a SHA-256, the form review files record.
pub fn short_hash(bytes: &[u8]) -> String {
    let mut hex = crate::tools::sha256_hex(bytes);
    hex.truncate(16);
    hex
}

fn walk_pattern(pattern: &Pattern<&str>, out: &mut MessageInfo) {
    for element in &pattern.elements {
        if let PatternElement::Placeable { expression } = element {
            walk_expression(expression, out);
        }
    }
}

fn walk_expression(expression: &Expression<&str>, out: &mut MessageInfo) {
    match expression {
        Expression::Select { selector, variants } => {
            walk_inline(selector, out);
            let mut keys = BTreeSet::new();
            for variant in variants {
                if let VariantKey::Identifier { name } = &variant.key {
                    keys.insert((*name).to_string());
                }
                if variant.default {
                    keys.insert("other".to_string());
                }
                walk_pattern(&variant.value, out);
            }
            let plural = keys
                .iter()
                .any(|k| k != "other" && PLURAL_KEYS.contains(&k.as_str()));
            if plural {
                out.plurals.push(keys);
            }
        }
        Expression::Inline(inline) => walk_inline(inline, out),
    }
}

fn walk_inline(inline: &InlineExpression<&str>, out: &mut MessageInfo) {
    match inline {
        InlineExpression::VariableReference { id } => {
            out.vars.insert(id.name.to_string());
        }
        InlineExpression::FunctionReference { arguments, .. }
        | InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => walk_args(arguments, out),
        InlineExpression::Placeable { expression } => walk_expression(expression, out),
        _ => {}
    }
}

fn walk_args(arguments: &CallArguments<&str>, out: &mut MessageInfo) {
    for arg in &arguments.positional {
        walk_inline(arg, out);
    }
    for arg in &arguments.named {
        walk_inline(&arg.value, out);
    }
}
