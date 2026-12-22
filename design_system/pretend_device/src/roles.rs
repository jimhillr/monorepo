//! Roles and accessible names, read from the screen's elements the way
//! Playwright's `getByRole` finds them: an explicit `role` first, else the
//! tag's own role; the name from `aria-label`, a `<label>`, the words
//! inside, then `alt`, `title` or `placeholder`. A simplified reading:
//! enough for a test to name what a person would see, not a full
//! accessibility tree.

use crate::elements::Element;
use std::fmt;

/// An element's role and accessible name, such as a `button` named "Start".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    pub role: String,
    pub name: String,
}

impl fmt::Display for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:?}", self.role, self.name)
    }
}

impl Named {
    /// Whether this is a `role` whose name holds `name`, ignoring case and
    /// spacing, as Playwright matches a name.
    #[must_use]
    pub fn is(&self, role: &str, name: &str) -> bool {
        self.role == role && squash(&self.name).contains(&squash(name))
    }
}

/// Every element with a role, in page order. Hidden ones are left out.
pub fn named(elements: &[Element]) -> Vec<Named> {
    let hidden = hidden(elements);
    elements
        .iter()
        .enumerate()
        .filter(|(i, _)| !hidden[*i])
        .filter_map(|(i, e)| {
            role(e).map(|role| Named {
                role: role.to_string(),
                name: name(elements, i),
            })
        })
        .collect()
}

/// The role the element plays, if any.
fn role(e: &Element) -> Option<&str> {
    if let Some(role) = e.attr("role") {
        return role.split_whitespace().next();
    }
    Some(match e.tag {
        "a" | "area" if e.attr("href").is_some() => "link",
        "button" => "button",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "input" => input_role(e.attr("type").unwrap_or("text")),
        "select" if e.attr("multiple").is_some() => "listbox",
        "select" => "combobox",
        "textarea" => "textbox",
        "option" => "option",
        "nav" => "navigation",
        "main" => "main",
        "header" => "banner",
        "footer" => "contentinfo",
        "aside" => "complementary",
        "form" => "form",
        "section" if e.attr("aria-label").is_some() => "region",
        "dialog" => "dialog",
        "ul" | "ol" | "menu" => "list",
        "li" => "listitem",
        "img" if e.attr("alt").is_some_and(|alt| !alt.is_empty()) => "img",
        "table" => "table",
        "tr" => "row",
        "td" => "cell",
        "th" => "columnheader",
        "progress" => "progressbar",
        "meter" => "meter",
        "p" => "paragraph",
        "fieldset" => "group",
        "hr" => "separator",
        _ => return None,
    })
}

fn input_role(kind: &str) -> &'static str {
    match kind {
        "checkbox" => "checkbox",
        "radio" => "radio",
        "range" => "slider",
        "number" => "spinbutton",
        "search" => "searchbox",
        "button" | "submit" | "reset" | "image" => "button",
        _ => "textbox",
    }
}

/// The accessible name of `elements[i]`.
fn name(elements: &[Element], i: usize) -> String {
    let e = &elements[i];
    if let Some(label) = e.attr("aria-label") {
        return tidy(label);
    }
    if let Some(label) = label_for(elements, i) {
        return label;
    }
    if !matches!(e.tag, "input" | "select" | "textarea") && !e.text.trim().is_empty() {
        return tidy(&e.text);
    }
    if e.tag == "input"
        && matches!(e.attr("type"), Some("button" | "submit" | "reset"))
        && let Some(value) = e.attr("value")
    {
        return tidy(value);
    }
    ["alt", "title", "placeholder"]
        .iter()
        .find_map(|a| e.attr(a))
        .map_or_default(tidy)
}

/// The words of the `<label>` for a field: one naming its `id` with `for`,
/// else the label it sits in.
fn label_for(elements: &[Element], i: usize) -> Option<String> {
    let e = &elements[i];
    if !matches!(e.tag, "input" | "select" | "textarea") {
        return None;
    }
    if let Some(id) = e.attr("id")
        && let Some(label) = elements
            .iter()
            .find(|l| l.tag == "label" && l.attr("for") == Some(id))
    {
        return Some(tidy(&label.text));
    }
    (0..i)
        .rev()
        .map(|l| (l, &elements[l]))
        .find(|(l, label)| {
            label.tag == "label" && label.attr("for").is_none() && i < l + subtree_len(elements, *l)
        })
        .map(|(_, label)| tidy(&label.text))
}

/// How many elements, itself included, the subtree at `start` spans.
fn subtree_len(elements: &[Element], start: usize) -> usize {
    1 + elements[start + 1..]
        .iter()
        .take_while(|e| e.depth > elements[start].depth)
        .count()
}

/// Which elements are hidden: `hidden`, `aria-hidden="true"`, or inside one.
fn hidden(elements: &[Element]) -> Vec<bool> {
    let mut out = vec![false; elements.len()];
    for (i, e) in elements.iter().enumerate() {
        if out[i] || e.attr("hidden").is_some() || e.attr("aria-hidden") == Some("true") {
            for slot in &mut out[i..i + subtree_len(elements, i)] {
                *slot = true;
            }
        }
    }
    out
}

/// `text` with its spacing collapsed and trimmed.
fn tidy(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` tidied and lowercased, to match names loosely.
fn squash(text: &str) -> String {
    tidy(text).to_lowercase()
}
