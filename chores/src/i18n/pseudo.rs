//! `chores i18n pseudo` (decision 0002 point 9): writes the two
//! pseudo-locales that are never shipped, next to each `en-US` folder:
//!
//! - `en-XA`: every letter accented, each text about 40% longer and the
//!   whole message in `⟦ ⟧`, to find hard-coded strings and clipped
//!   layouts.
//! - `ar-XB`: each text wrapped in right-to-left override marks, for a page
//!   rendered `dir="rtl"`, to find layout that assumes left-to-right.
//!
//! Only text changes: ids, variables, selectors, variant keys and terms
//! stay as they are, so the files load like the `en-US` ones. The folders
//! are build output and git ignores them.

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement, Resource};
use fluent_syntax::serializer;

/// How a pseudo-locale changes one piece of text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Long,
    Mirrored,
}

impl Kind {
    pub const ALL: [(Self, &'static str); 2] = [(Self::Long, "en-XA"), (Self::Mirrored, "ar-XB")];

    fn text(self, text: &str) -> String {
        let core = text.trim();
        if core.is_empty() {
            return text.to_string();
        }
        let start = text.len() - text.trim_start().len();
        let end = start + core.len();
        let changed = match self {
            Self::Long => long(core),
            Self::Mirrored => format!("\u{202E}{core}\u{202C}"),
        };
        format!("{}{changed}{}", &text[..start], &text[end..])
    }
}

const FILLER: &str = "one two three four five six seven eight nine ten";

/// Accents every ASCII letter and adds 40% of filler.
fn long(text: &str) -> String {
    let mut out: String = text.chars().map(accent).collect();
    let extra = (text.chars().count() * 2).div_ceil(5);
    out.push(' ');
    out.extend(FILLER.chars().cycle().take(extra).map(accent));
    out.truncate(out.trim_end().len());
    out
}

fn accent(c: char) -> char {
    const PLAIN: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const ACCENTED: &str = "åƀçđéƒĝĥîĵķļɱñöþǫŕšţûṽŵẋýžÅƁÇĐÉƑĜĤÎĴĶĻṀÑÖÞǪŔŠŢÛṼŴẊÝŽ";
    PLAIN
        .chars()
        .position(|p| p == c)
        .and_then(|i| ACCENTED.chars().nth(i))
        .unwrap_or(c)
}

/// The pseudo-locale of a parsed `en-US` file, serialized.
pub fn transform(resource: &Resource<&str>, kind: Kind) -> String {
    // Two passes over the same walk: the first makes each new text, the
    // second points the copy's text elements at them.
    let mut made: Vec<String> = Vec::new();
    let mut first = resource.clone();
    walk_resource(&mut first, kind, &mut |text| {
        made.push(kind.text(text));
        text
    });
    let mut texts = made.iter();
    let mut copy = resource.clone();
    walk_resource(&mut copy, kind, &mut |text| {
        texts.next().map_or(text, String::as_str)
    });
    serializer::serialize(&copy)
}

fn walk_resource<'a>(
    resource: &mut Resource<&'a str>,
    kind: Kind,
    f: &mut dyn FnMut(&'a str) -> &'a str,
) {
    for entry in &mut resource.body {
        if let Entry::Message(message) = entry {
            if let Some(value) = &mut message.value {
                walk_pattern(value, f);
                bracket(value, kind);
            }
            for attribute in &mut message.attributes {
                walk_pattern(&mut attribute.value, f);
                bracket(&mut attribute.value, kind);
            }
        }
    }
}

/// `⟦ ⟧` around a long pseudo message, so a cut-off one shows.
fn bracket(pattern: &mut Pattern<&str>, kind: Kind) {
    if kind == Kind::Long {
        pattern
            .elements
            .insert(0, PatternElement::TextElement { value: "⟦" });
        pattern
            .elements
            .push(PatternElement::TextElement { value: "⟧" });
    }
}

fn walk_pattern<'a>(pattern: &mut Pattern<&'a str>, f: &mut dyn FnMut(&'a str) -> &'a str) {
    for element in &mut pattern.elements {
        match element {
            PatternElement::TextElement { value } => *value = f(value),
            PatternElement::Placeable { expression } => walk_expression(expression, f),
        }
    }
}

fn walk_expression<'a>(
    expression: &mut Expression<&'a str>,
    f: &mut dyn FnMut(&'a str) -> &'a str,
) {
    match expression {
        Expression::Select { variants, .. } => {
            for variant in variants {
                walk_pattern(&mut variant.value, f);
            }
        }
        Expression::Inline(InlineExpression::Placeable { expression }) => {
            walk_expression(expression, f);
        }
        Expression::Inline(_) => {}
    }
}
