//! Reads every element on the screen, in page order, from the
//! `VirtualDom`'s templates: its tag, attributes, event listeners and the
//! words inside it. Pressing finds its target here, and so do roles.

use dioxus::dioxus_core::{
    AttributeValue, DynamicNode, ElementId, TemplateAttribute, TemplateNode, VNode,
};
use dioxus::prelude::*;

/// One element on the screen.
pub struct Element {
    pub tag: &'static str,
    /// Its attributes with a text value (`true` for a set boolean).
    pub attrs: Vec<(&'static str, String)>,
    /// Its events, such as `click` (not `mounted`).
    pub events: Vec<&'static str>,
    /// Where events are sent, when it listens for any.
    pub id: Option<ElementId>,
    /// Every word inside it, in order.
    pub text: String,
    /// How many elements it sits inside.
    pub depth: usize,
}

impl Element {
    /// The value of attribute `name`, if it has one.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.as_str())
    }

    /// Its words to press it by: its `aria-label` and `name`, then the
    /// words inside it.
    pub fn words(&self) -> String {
        let mut words = String::new();
        for (name, value) in &self.attrs {
            if matches!(*name, "aria-label" | "name") {
                words.push_str(value);
                words.push(' ');
            }
        }
        words.push_str(&self.text);
        words
    }
}

/// Every element on the screen, in page order.
pub fn elements(dom: &VirtualDom) -> Vec<Element> {
    let mut out = Vec::new();
    node(dom, dom.base_scope().root_node(), 0, &mut out);
    out
}

/// Walks `vnode`, returning the words inside it.
fn node(dom: &VirtualDom, vnode: &VNode, depth: usize, out: &mut Vec<Element>) -> String {
    let mut text = String::new();
    for root in vnode.template.roots {
        text.push_str(&template(dom, vnode, root, depth, out));
    }
    text
}

fn template(
    dom: &VirtualDom,
    vnode: &VNode,
    t: &TemplateNode,
    depth: usize,
    out: &mut Vec<Element>,
) -> String {
    match t {
        TemplateNode::Element {
            tag,
            attrs,
            children,
            ..
        } => {
            let index = out.len();
            out.push(element(dom, vnode, tag, attrs, depth));
            let mut text = String::new();
            for child in *children {
                text.push_str(&template(dom, vnode, child, depth + 1, out));
            }
            out[index].text.clone_from(&text);
            text
        }
        TemplateNode::Text { text } => (*text).to_string(),
        TemplateNode::Dynamic { id } => dynamic(dom, vnode, *id, depth, out),
    }
}

/// An element's tag, attributes and listeners, before its words.
fn element(
    dom: &VirtualDom,
    vnode: &VNode,
    tag: &'static str,
    attrs: &[TemplateAttribute],
    depth: usize,
) -> Element {
    let mut found = Element {
        tag,
        attrs: Vec::new(),
        events: Vec::new(),
        id: None,
        text: String::new(),
        depth,
    };
    for attr in attrs {
        match attr {
            TemplateAttribute::Static { name, value, .. } => {
                found.attrs.push((name, (*value).to_string()));
            }
            TemplateAttribute::Dynamic { id: index } => {
                for a in &vnode.dynamic_attrs[*index] {
                    match &a.value {
                        AttributeValue::Listener(_) if a.name != "onmounted" => {
                            found.events.push(&a.name[2..]);
                            found.id = vnode.mounted_dynamic_attribute(*index, dom);
                        }
                        AttributeValue::Text(value) => found.attrs.push((a.name, value.clone())),
                        AttributeValue::Bool(true) => found.attrs.push((a.name, "true".into())),
                        AttributeValue::Int(value) => found.attrs.push((a.name, value.to_string())),
                        AttributeValue::Float(value) => {
                            found.attrs.push((a.name, value.to_string()));
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    found
}

fn dynamic(
    dom: &VirtualDom,
    vnode: &VNode,
    index: usize,
    depth: usize,
    out: &mut Vec<Element>,
) -> String {
    match &vnode.dynamic_nodes[index] {
        DynamicNode::Component(c) => c
            .mounted_scope(index, vnode, dom)
            .map_or_default(|scope| node(dom, scope.root_node(), depth, out)),
        DynamicNode::Fragment(nodes) => nodes.iter().map(|n| node(dom, n, depth, out)).collect(),
        DynamicNode::Text(t) => t.value.clone(),
        DynamicNode::Placeholder(_) => String::new(),
    }
}
