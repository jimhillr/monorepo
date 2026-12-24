//! Split the drawing kit's SVG into layers. An element's `data-layer`
//! attribute puts it and everything inside it on that layer; untagged
//! elements are `scene`. A group that holds more than one layer is copied
//! into each, keeping its transform and filter, so every layer draws in the
//! same place it did in the kit. Definitions (gradients, clip paths,
//! filters) are moved to one shared `<defs>`; elements outside the SVG
//! namespace (metadata a file store adds) are dropped.

use std::fmt::Write as _;

use anyhow::{Context, Result, bail};
use roxmltree::{Document, Node, NodeType};

use super::layer::Layer;

const SVG_NS: &str = "http://www.w3.org/2000/svg";
const XLINK_NS: &str = "http://www.w3.org/1999/xlink";
const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// The attribute the drawing kit tags layers with.
pub const ATTR: &str = "data-layer";

/// Elements that only define things others use: kept once, in `<defs>`.
const RESOURCES: [&str; 10] = [
    "defs",
    "style",
    "clipPath",
    "mask",
    "filter",
    "linearGradient",
    "radialGradient",
    "pattern",
    "symbol",
    "marker",
];

/// The source picture's coordinate box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A source SVG split into layers.
#[derive(Clone, Debug)]
pub struct Split {
    pub view: ViewBox,
    /// Every definition, ready to go inside one `<defs>`.
    pub defs: String,
    /// Each layer the source has, bottom first, with its markup.
    pub layers: Vec<(Layer, String)>,
}

impl Split {
    /// The markup of one layer, if the source has it.
    #[must_use]
    pub fn layer(&self, which: &Layer) -> Option<&str> {
        self.layers
            .iter()
            .find(|(l, _)| l == which)
            .map(|(_, m)| m.as_str())
    }
}

/// Split `svg` into layers.
///
/// # Errors
///
/// When the text isn't SVG, has no usable `viewBox`, or a `data-layer`
/// value is unknown.
pub fn split(svg: &str) -> Result<Split> {
    let doc = Document::parse(svg).context("reading the drawing kit's SVG")?;
    let root = doc.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NS) {
        bail!("the drawing kit's file is not an <svg> document");
    }
    let view = view_box(root)?;
    let base = own_layer(root, &Layer::Scene)?;
    let mut found = vec![Layer::Scene];
    for node in root.descendants().filter(Node::is_element) {
        if let Some(value) = node.attribute(ATTR) {
            let layer = Layer::parse(value)?;
            if !found.contains(&layer) {
                found.push(layer);
            }
        }
    }
    found.sort_by(Layer::stack_order);
    let mut defs = String::new();
    for node in root.descendants().filter(|n| is_svg(*n)) {
        let name = node.tag_name().name();
        let inside = node
            .ancestors()
            .skip(1)
            .any(|a| is_svg(a) && RESOURCES.contains(&a.tag_name().name()));
        if inside {
            continue;
        }
        if name == "defs" {
            for child in node.children() {
                write_all(child, &mut defs);
            }
        } else if RESOURCES.contains(&name) {
            write_all(node, &mut defs);
        }
    }
    let mut layers = Vec::new();
    for layer in found {
        let mut markup = String::new();
        for child in root.children() {
            emit(child, &base, &layer, &mut markup)?;
        }
        layers.push((layer, markup));
    }
    Ok(Split { view, defs, layers })
}

fn view_box(root: Node) -> Result<ViewBox> {
    let text = root
        .attribute("viewBox")
        .context("the drawing kit's SVG has no viewBox")?;
    let nums: Vec<f64> = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .with_context(|| format!("viewBox {text:?} is not four numbers"))?;
    let [x, y, w, h] = nums[..] else {
        bail!("viewBox {text:?} is not four numbers");
    };
    if w <= 0.0 || h <= 0.0 {
        bail!("viewBox {text:?} has no area");
    }
    Ok(ViewBox { x, y, w, h })
}

fn is_svg(node: Node) -> bool {
    node.is_element() && node.tag_name().namespace() == Some(SVG_NS)
}

fn own_layer(node: Node, inherited: &Layer) -> Result<Layer> {
    node.attribute(ATTR)
        .map_or_else(|| Ok(inherited.clone()), Layer::parse)
}

/// Write `node` into `out` if it, or anything inside it, is on `want`.
/// Returns whether anything was written.
fn emit(node: Node, inherited: &Layer, want: &Layer, out: &mut String) -> Result<bool> {
    match node.node_type() {
        NodeType::Text => {
            let text = node.text().unwrap_or_default();
            if inherited == want {
                out.push_str(&escape(text, false));
                return Ok(!text.trim().is_empty());
            }
            Ok(false)
        }
        NodeType::Element => {
            if !is_svg(node) || RESOURCES.contains(&node.tag_name().name()) {
                return Ok(false);
            }
            if matches!(node.tag_name().name(), "title" | "desc" | "metadata") {
                return Ok(false);
            }
            let own = own_layer(node, inherited)?;
            let mut inner = String::new();
            let mut any = false;
            for child in node.children() {
                any |= emit(child, &own, want, &mut inner)?;
            }
            let has_parts = node
                .children()
                .any(|c| is_svg(c) && !RESOURCES.contains(&c.tag_name().name()));
            let whole = own == *want && !has_parts;
            if any || whole {
                // A group copied only to carry its transform keeps no id, so
                // two layers never share one.
                open_tag(node, own == *want, out);
                out.push_str(&inner);
                let _ = write!(out, "</{}>", node.tag_name().name());
                return Ok(true);
            }
            Ok(false)
        }
        _ => Ok(false),
    }
}

/// Write a whole subtree as it is (used for definitions).
fn write_all(node: Node, out: &mut String) {
    match node.node_type() {
        NodeType::Text => out.push_str(&escape(node.text().unwrap_or_default(), false)),
        NodeType::Element if is_svg(node) => {
            open_tag(node, true, out);
            for child in node.children() {
                write_all(child, out);
            }
            let _ = write!(out, "</{}>", node.tag_name().name());
        }
        _ => {}
    }
}

fn open_tag(node: Node, keep_id: bool, out: &mut String) {
    let _ = write!(out, "<{}", node.tag_name().name());
    for attr in node.attributes() {
        let name = match attr.namespace() {
            None if attr.name() == ATTR => continue,
            None if attr.name() == "id" && !keep_id => continue,
            None => attr.name().to_owned(),
            Some(XLINK_NS) => format!("xlink:{}", attr.name()),
            Some(XML_NS) => format!("xml:{}", attr.name()),
            Some(_) => continue,
        };
        let _ = write!(out, " {name}=\"{}\"", escape(attr.value(), true));
    }
    out.push('>');
}

/// Escape text for XML; `quote` also escapes `"` for attribute values.
#[must_use]
pub fn escape(text: &str, quote: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if quote => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const KIT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 1325 675">
  <metadata><c2pa xmlns="urn:c2pa">blob</c2pa></metadata>
  <defs><linearGradient id="sky"><stop offset="0" stop-color="#9cf"/></linearGradient></defs>
  <rect id="bg" width="1325" height="675" fill="url(#sky)"/>
  <g id="wall" transform="translate(10 0)" filter="url(#ink)">
    <filter id="ink"><feGaussianBlur stdDeviation="1"/></filter>
    <path d="M0 0 L100 0 L100 600Z" fill="#888"/>
    <g data-layer="figure:Kate"><circle cx="50" cy="300" r="20"/></g>
    <g data-layer="front"><rect x="40" y="310" width="30" height="30"/></g>
  </g>
  <g data-layer="eggs"><use xlink:href="#otter" x="5"/></g>
  <text data-layer="diagram" x="9" y="9">gravity <tspan fill="red">down</tspan></text>
</svg>"##;

    #[test]
    fn splits_by_tag_and_keeps_group_transforms() -> Result<()> {
        let s = split(KIT)?;
        assert_eq!(s.view.w, 1325.0);
        let names: Vec<String> = s.layers.iter().map(|(l, _)| l.name()).collect();
        assert_eq!(names, ["scene", "figure-kate", "front", "diagram", "eggs"]);

        let scene = s.layer(&Layer::Scene).unwrap_or_default();
        assert!(scene.contains(r#"<rect id="bg""#));
        assert!(scene.contains(r#"id="wall""#) && scene.contains("<path"));
        assert!(!scene.contains("circle") && !scene.contains("c2pa"));

        let kate = s.layer(&Layer::Figure("kate".into())).unwrap_or_default();
        assert!(kate.contains(r#"<g transform="translate(10 0)" filter="url(#ink)">"#));
        assert!(
            kate.contains("<circle") && !kate.contains("<path") && !kate.contains("id=\"wall\"")
        );
        assert!(!kate.contains(ATTR));

        let eggs = s.layer(&Layer::Eggs).unwrap_or_default();
        assert!(eggs.contains(r##"xlink:href="#otter""##));
        let diagram = s.layer(&Layer::Diagram).unwrap_or_default();
        assert!(diagram.contains("gravity <tspan fill=\"red\">down</tspan>"));

        assert!(s.defs.contains(r#"<linearGradient id="sky">"#));
        assert!(s.defs.contains(r#"<filter id="ink">"#));
        assert!(!scene.contains("<filter") && !scene.contains("<defs"));
        Ok(())
    }

    #[test]
    fn keeps_characters_in_the_order_they_are_drawn() -> Result<()> {
        let s = split(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 1"><g data-layer="front"><path/></g><g data-layer="figure:nia"><path/></g><g data-layer="figure:burr"><path/></g><g data-layer="figure:nia"><path/></g></svg>"#,
        )?;
        let names: Vec<String> = s.layers.iter().map(|(l, _)| l.name()).collect();
        assert_eq!(names, ["scene", "figure-nia", "figure-burr", "front"]);
        Ok(())
    }

    #[test]
    fn refuses_bad_input() {
        assert!(split("<html/>").is_err());
        assert!(split(r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#).is_err());
        assert!(
            split(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 1"><g data-layer="sky"/></svg>"#)
                .is_err()
        );
    }
}
