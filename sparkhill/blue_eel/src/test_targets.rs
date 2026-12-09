//! Finds what a learner can press on a test screen (`test_device.rs`) by
//! what it says, so a test presses "Start" rather than a numbered element:
//! each element with an event listener, in page order, with its words.

use dioxus::dioxus_core::{
    AttributeValue, DynamicNode, ElementId, TemplateAttribute, TemplateNode, VNode,
};
use dioxus::prelude::*;

/// An element a test can press, pick in or submit.
pub struct Target {
    /// Its events, such as `click`.
    pub events: Vec<&'static str>,
    pub id: ElementId,
    /// Its words, `aria-label` and `name`, to find it by.
    pub words: String,
}

/// Every target on the screen, in page order.
pub fn targets(dom: &VirtualDom) -> Vec<Target> {
    let mut out = Vec::new();
    node(dom, dom.base_scope().root_node(), &mut out);
    out
}

fn node(dom: &VirtualDom, vnode: &VNode, out: &mut Vec<Target>) {
    for root in vnode.template.roots {
        template(dom, vnode, root, out);
    }
}

fn template(dom: &VirtualDom, vnode: &VNode, t: &TemplateNode, out: &mut Vec<Target>) {
    match t {
        TemplateNode::Element {
            attrs, children, ..
        } => {
            let mut events = Vec::new();
            let mut words = String::new();
            let mut id = None;
            for attr in *attrs {
                match attr {
                    TemplateAttribute::Static { name, value, .. } => {
                        if matches!(*name, "aria-label" | "name") {
                            words.push_str(value);
                            words.push(' ');
                        }
                    }
                    TemplateAttribute::Dynamic { id: index } => {
                        for a in &vnode.dynamic_attrs[*index] {
                            match &a.value {
                                AttributeValue::Listener(_) if a.name != "onmounted" => {
                                    events.push(&a.name[2..]);
                                    id = vnode.mounted_dynamic_attribute(*index, dom);
                                }
                                AttributeValue::Text(value)
                                    if matches!(a.name, "aria-label" | "name") =>
                                {
                                    words.push_str(value);
                                    words.push(' ');
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            if let (false, Some(id)) = (events.is_empty(), id) {
                for child in *children {
                    text(dom, vnode, child, &mut words);
                }
                out.push(Target { events, id, words });
            }
            for child in *children {
                template(dom, vnode, child, out);
            }
        }
        TemplateNode::Dynamic { id } => dynamic(dom, vnode, *id, out),
        TemplateNode::Text { .. } => {}
    }
}

fn dynamic(dom: &VirtualDom, vnode: &VNode, index: usize, out: &mut Vec<Target>) {
    match &vnode.dynamic_nodes[index] {
        DynamicNode::Component(c) => {
            if let Some(scope) = c.mounted_scope(index, vnode, dom) {
                node(dom, scope.root_node(), out);
            }
        }
        DynamicNode::Fragment(nodes) => {
            for n in nodes {
                node(dom, n, out);
            }
        }
        DynamicNode::Text(_) | DynamicNode::Placeholder(_) => {}
    }
}

/// Adds the words inside `t` to `words`.
fn text(dom: &VirtualDom, vnode: &VNode, t: &TemplateNode, words: &mut String) {
    match t {
        TemplateNode::Element { children, .. } => {
            for child in *children {
                text(dom, vnode, child, words);
            }
        }
        TemplateNode::Text { text } => words.push_str(text),
        TemplateNode::Dynamic { id } => match &vnode.dynamic_nodes[*id] {
            DynamicNode::Text(t) => words.push_str(&t.value),
            DynamicNode::Component(c) => {
                if let Some(scope) = c.mounted_scope(*id, vnode, dom) {
                    let root = scope.root_node();
                    for r in root.template.roots {
                        text(dom, root, r, words);
                    }
                }
            }
            DynamicNode::Fragment(nodes) => {
                for n in nodes {
                    for r in n.template.roots {
                        text(dom, n, r, words);
                    }
                }
            }
            DynamicNode::Placeholder(_) => {}
        },
    }
}
