//! The jimhillr favicon system (design_system/docs/favicons.md).
//!
//! Every project's icon is a scene on the jimhillr hill: the same rounded
//! tile, the same hill along the bottom in its plane's colour, and the
//! project's own motif in the sky above it. A project describes only its
//! motif and colours in `<project>/docs/favicon.toml`; this crate checks that
//! file and composes the SVG, so every icon shares the frame and a new
//! project gets one by writing a few lines.
//!
//! It has no rendering dependencies, so `chores favicons` can check every
//! project cheaply. The `favicons` binary in `design_system/favicons` turns
//! the SVG into PNG and ICO files.

use serde::Deserialize;
use std::fmt::Write as _;
use std::path::Path;

/// Where a project keeps its favicon spec, relative to the project.
pub const SPEC_FILE: &str = "docs/favicon.toml";
/// Where the composed SVG of a project's main icon goes, relative to the project.
pub const SVG_FILE: &str = "docs/favicon.svg";
/// The grid every motif is drawn on.
pub const GRID: u32 = 32;
/// The tile's corner radius on the grid.
pub const RADIUS: u32 = 7;
/// The jimhillr hill, the same in every icon: a gentle rise whose top is
/// at y = 23 in the middle of the tile. Motifs stand on it.
pub const HILL: &str = "M0 26.5C6 22 26 22 32 26.5V32H0Z";
/// The default ink: a warm white.
pub const INK: &str = "#fffaf0";
/// The lowest contrast allowed between the ink and the sky (WCAG ratio).
pub const MIN_INK_CONTRAST: f64 = 3.0;

/// The hill's colour for each plane (standards/docs/planes.md).
#[must_use]
pub fn hill_colour(plane: &str) -> Option<&'static str> {
    match plane {
        "product" => Some("#5fae4e"),
        "shared" => Some("#8a6fc4"),
        "dev" => Some("#b9875a"),
        _ => None,
    }
}

/// Elements a motif may use: plain shapes and groups, nothing that loads,
/// links or runs anything.
const ELEMENTS: &[&str] = &[
    "path", "circle", "ellipse", "rect", "line", "polyline", "polygon", "g",
];
/// Text a motif must not contain anywhere.
const FORBIDDEN: &[&str] = &[
    "href", "url(", "script", "style", "<!", "<?", "&", "on", "xmlns",
];

/// A project's `docs/favicon.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// The plane, when the project has no `docs/project.toml` to read it from.
    pub plane: Option<String>,
    /// The project's main icon.
    #[serde(flatten)]
    pub icon: Icon,
    /// Icons for apps inside the project that need their own, such as Blue
    /// Eel inside sparkhill.
    #[serde(default)]
    pub extra: Vec<Extra>,
}

/// An extra icon: its name and its drawing.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extra {
    /// Short name, used in `docs/favicon-<name>.svg`.
    pub name: String,
    #[serde(flatten)]
    pub icon: Icon,
}

/// One icon's drawing and where its files go.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Icon {
    /// What the picture shows, in a few words. Becomes the SVG's title.
    pub motif: String,
    /// The tile's background colour, `#rrggbb`.
    pub sky: String,
    /// The motif's main colour. Defaults to [`INK`].
    pub ink: Option<String>,
    /// A second colour for details.
    pub accent: Option<String>,
    /// The motif: SVG shapes on the 32 by 32 grid. `{ink}`, `{accent}`,
    /// `{sky}` and `{hill}` are replaced with the colours.
    pub art: String,
    /// Copies the project's apps serve, relative to the project.
    #[serde(default)]
    pub output: Vec<Output>,
}

/// A file an app serves.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    /// Relative to the project. The extension picks the format: `.svg`,
    /// `.png` (needs `size`) or `.ico` (16, 32 and 48 pixels).
    pub path: String,
    /// Width and height in pixels, for a PNG.
    pub size: Option<u32>,
}

/// An output's format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    /// The composed SVG, byte for byte.
    Svg,
    /// A square PNG with no rounded corners: home screens round them.
    Png(u32),
    /// A Windows icon holding 16, 32 and 48 pixel PNGs of the rounded tile.
    Ico,
}

impl Output {
    /// The format, from the extension and size.
    ///
    /// # Errors
    /// An unknown extension, a PNG without a size or a size out of range.
    pub fn format(&self) -> Result<Format, String> {
        let ext = Path::new(&self.path)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default();
        match (ext, self.size) {
            ("svg", None) => Ok(Format::Svg),
            ("ico", None) => Ok(Format::Ico),
            ("png", Some(s)) if (16..=1024).contains(&s) => Ok(Format::Png(s)),
            ("png", _) => Err(format!("{}: a PNG needs a size from 16 to 1024", self.path)),
            _ => Err(format!(
                "{}: outputs are .svg, .ico, or .png with a size (and only a PNG has a size)",
                self.path
            )),
        }
    }
}

/// Read a spec from TOML text.
///
/// # Errors
/// The TOML doesn't parse or has unknown keys.
pub fn parse(text: &str) -> Result<Spec, String> {
    toml::from_str(text).map_err(|e| e.to_string())
}

/// Read the `plane` from a project's `docs/project.toml` text.
#[must_use]
pub fn plane_of(project_toml: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct P {
        plane: Option<String>,
    }
    toml::from_str::<P>(project_toml).ok()?.plane
}

/// Parse `#rrggbb`.
fn rgb(hex: &str) -> Option<[u8; 3]> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

fn luminance([r, g, b]: [u8; 3]) -> f64 {
    let lin = |c: u8| {
        let c = f64::from(c) / 255.0;
        if c <= 0.040_45 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)
}

/// WCAG contrast ratio between two `#rrggbb` colours.
#[must_use]
pub fn contrast(a: &str, b: &str) -> Option<f64> {
    let (la, lb) = (luminance(rgb(a)?), luminance(rgb(b)?));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    Some((hi + 0.05) / (lo + 0.05))
}

/// The element names a motif uses, in order.
fn element_names(art: &str) -> Vec<String> {
    art.split('<')
        .skip(1)
        .map(|s| {
            s.trim_start_matches('/')
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect()
        })
        .collect()
}

/// Words in a motif that start an attribute, so `on...` is caught only as
/// an attribute name, not inside `polygon` or `none`.
fn attribute_names(art: &str) -> Vec<String> {
    let mut out = Vec::new();
    for tag in art.split('<').skip(1) {
        let body = tag.split('>').next().unwrap_or_default();
        let mut in_quote = false;
        let mut word = String::new();
        let mut words = Vec::new();
        for c in body.chars() {
            if c == '"' || c == '\'' {
                in_quote = !in_quote;
                continue;
            }
            if in_quote {
                continue;
            }
            if c.is_ascii_alphanumeric() || c == '-' || c == ':' {
                word.push(c);
            } else if !word.is_empty() {
                words.push(std::mem::take(&mut word));
            }
        }
        if !word.is_empty() {
            words.push(word);
        }
        // The first word is the element name.
        out.extend(words.into_iter().skip(1));
    }
    out
}

impl Icon {
    /// The ink colour.
    #[must_use]
    pub fn ink(&self) -> &str {
        self.ink.as_deref().unwrap_or(INK)
    }

    /// Everything wrong with this icon's drawing and colours.
    #[must_use]
    pub fn problems(&self) -> Vec<String> {
        let mut out = Vec::new();
        if self.motif.trim().is_empty() || self.motif.contains(['<', '>', '&']) {
            out.push("motif: say what the picture shows, in plain words".into());
        }
        for (name, c) in [
            ("sky", Some(self.sky.as_str())),
            ("ink", self.ink.as_deref()),
            ("accent", self.accent.as_deref()),
        ] {
            if let Some(c) = c
                && rgb(c).is_none()
            {
                out.push(format!("{name}: {c:?} is not a #rrggbb colour"));
            }
        }
        if let Some(r) = contrast(self.ink(), &self.sky)
            && r < MIN_INK_CONTRAST
        {
            out.push(format!(
                "ink {} on sky {} is {r:.2}:1; it needs {MIN_INK_CONTRAST}:1",
                self.ink(),
                self.sky
            ));
        }
        if self.art.contains("{accent}") && self.accent.is_none() {
            out.push("art uses {accent} but no accent is set".into());
        }
        for e in element_names(&self.art) {
            if !ELEMENTS.contains(&e.as_str()) {
                out.push(format!(
                    "art: <{e}> isn't allowed; use {}",
                    ELEMENTS.join(", ")
                ));
            }
        }
        let lower = self.art.to_ascii_lowercase();
        for f in FORBIDDEN.iter().filter(|f| **f != "on") {
            if lower.contains(f) {
                out.push(format!("art: {f:?} isn't allowed"));
            }
        }
        for a in attribute_names(&lower) {
            if a.starts_with("on") || a.contains(':') {
                out.push(format!("art: attribute {a:?} isn't allowed"));
            }
        }
        for o in &self.output {
            if let Err(e) = o.format() {
                out.push(e);
            }
        }
        out
    }

    /// The motif with its colour placeholders filled in.
    fn painted(&self, hill: &str) -> String {
        self.art
            .replace("{ink}", self.ink())
            .replace("{accent}", self.accent.as_deref().unwrap_or(INK))
            .replace("{sky}", &self.sky)
            .replace("{hill}", hill)
    }
}

/// The two shapes of tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    /// Rounded corners, for browser tabs.
    Rounded,
    /// Square, for home screens, which round the corners themselves.
    Square,
}

/// Compose an icon's SVG.
///
/// `title` names the project (or app); `source` is the spec's path from the
/// repo root, written into a comment so a reader knows what to edit.
#[must_use]
pub fn compose(icon: &Icon, hill: &str, title: &str, source: &str, tile: Tile) -> String {
    let radius = match tile {
        Tile::Rounded => RADIUS,
        Tile::Square => 0,
    };
    let mut s = String::new();
    let _ = writeln!(
        s,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {GRID} {GRID}">"#
    );
    let _ = writeln!(s, "  <title>{title}: {}</title>", icon.motif.trim());
    let _ = writeln!(
        s,
        "  <!-- Generated from {source} by the jimhillr favicon system (design_system/docs/favicons.md). Edit that file, not this one. -->"
    );
    let _ = writeln!(
        s,
        r#"  <clipPath id="tile"><rect width="{GRID}" height="{GRID}" rx="{radius}"/></clipPath>"#
    );
    let _ = writeln!(s, r#"  <g clip-path="url(#tile)">"#);
    let _ = writeln!(
        s,
        r#"    <rect width="{GRID}" height="{GRID}" fill="{}"/>"#,
        icon.sky
    );
    let _ = writeln!(s, r#"    <path d="{HILL}" fill="{hill}"/>"#);
    for line in icon.painted(hill).lines() {
        let line = line.trim_end();
        if !line.trim().is_empty() {
            let _ = writeln!(s, "    {}", line.trim_start());
        }
    }
    s.push_str("  </g>\n</svg>\n");
    s
}

/// The file name of an icon's canonical SVG, relative to the project.
#[must_use]
pub fn svg_file(extra: Option<&str>) -> String {
    match extra {
        None => SVG_FILE.to_string(),
        Some(n) => format!("docs/favicon-{n}.svg"),
    }
}

/// A project's name as people read it: `bear_down` is "Bear Down".
#[must_use]
pub fn display_name(project: &str) -> String {
    project
        .split(['_', '-'])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// One icon of a project, ready to write: what it is called, its spec and
/// its canonical SVG's path.
pub struct Planned<'a> {
    pub title: String,
    pub icon: &'a Icon,
    pub svg_file: String,
}

/// Every icon a spec describes: the main one first, then the extras.
///
/// # Errors
/// Two extras share a name, or a name isn't lowercase letters, digits and `_`.
pub fn icons<'a>(project: &str, spec: &'a Spec) -> Result<Vec<Planned<'a>>, String> {
    let mut out = vec![Planned {
        title: display_name(project),
        icon: &spec.icon,
        svg_file: svg_file(None),
    }];
    for e in &spec.extra {
        if e.name.is_empty()
            || !e
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return Err(format!(
                "extra {:?}: names are lowercase letters, digits and _",
                e.name
            ));
        }
        let file = svg_file(Some(&e.name));
        if out.iter().any(|p| p.svg_file == file) {
            return Err(format!("extra {:?} appears twice", e.name));
        }
        out.push(Planned {
            title: display_name(&e.name),
            icon: &e.icon,
            svg_file: file,
        });
    }
    Ok(out)
}

/// One icon of a project, composed.
pub struct Composed {
    /// The icon's spec.
    pub icon: Icon,
    /// Its canonical SVG's path from the repo root.
    pub svg_file: String,
    /// The rounded SVG, for tabs and for every `.svg` output.
    pub rounded: String,
    /// The square SVG, for PNG outputs.
    pub square: String,
}

/// Read a project's spec and compose its icons. `project` is a top-level
/// folder of the repo at `root`.
///
/// # Errors
/// Every problem found: no spec, a spec that doesn't parse, no plane, or a
/// drawing that breaks the rules.
pub fn load(root: &Path, project: &str) -> Result<Vec<Composed>, Vec<String>> {
    let dir = root.join(project);
    let source = format!("{project}/{SPEC_FILE}");
    let text = std::fs::read_to_string(dir.join(SPEC_FILE))
        .map_err(|_| vec![format!("{project}: no {SPEC_FILE}")])?;
    let spec = parse(&text).map_err(|e| vec![format!("{source}: {e}")])?;
    let plane = spec.plane.clone().or_else(|| {
        std::fs::read_to_string(dir.join("docs/project.toml"))
            .ok()
            .and_then(|t| plane_of(&t))
    });
    let hill = plane.as_deref().and_then(hill_colour).ok_or_else(|| {
        vec![format!(
            "{project}: no plane (product, shared or dev) in docs/project.toml or {SPEC_FILE}"
        )]
    })?;
    let planned = icons(project, &spec).map_err(|e| vec![format!("{source}: {e}")])?;
    let mut problems = Vec::new();
    let mut out = Vec::new();
    for p in planned {
        let found = p.icon.problems();
        if found.is_empty() {
            out.push(Composed {
                icon: p.icon.clone(),
                svg_file: format!("{project}/{}", p.svg_file),
                rounded: compose(p.icon, hill, &p.title, &source, Tile::Rounded),
                square: compose(p.icon, hill, &p.title, &source, Tile::Square),
            });
        } else {
            problems.extend(
                found
                    .into_iter()
                    .map(|e| format!("{source} ({}): {e}", p.title)),
            );
        }
    }
    if problems.is_empty() {
        Ok(out)
    } else {
        Err(problems)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const GOOD: &str = r##"
motif = "a sun"
sky = "#2b6cb0"
art = '<circle cx="16" cy="14" r="6" fill="{ink}"/>'

[[output]]
path = "web/public/favicon.svg"

[[output]]
path = "web/public/apple-touch-icon.png"
size = 180
"##;

    #[test]
    fn a_good_spec_has_no_problems() {
        let spec = parse(GOOD).unwrap();
        assert!(
            spec.icon.problems().is_empty(),
            "{:?}",
            spec.icon.problems()
        );
        assert_eq!(spec.icon.output[1].format(), Ok(Format::Png(180)));
    }

    #[test]
    fn compose_puts_the_motif_on_the_hill() {
        let spec = parse(GOOD).unwrap();
        let svg = compose(
            &spec.icon,
            "#5fae4e",
            "Demo",
            "demo/docs/favicon.toml",
            Tile::Rounded,
        );
        assert!(svg.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">"#));
        assert!(svg.contains("<title>Demo: a sun</title>"));
        assert!(svg.contains(r#"rx="7""#));
        assert!(svg.contains(&format!(r##"<path d="{HILL}" fill="#5fae4e"/>"##)));
        assert!(svg.contains(r##"<circle cx="16" cy="14" r="6" fill="#fffaf0"/>"##));
        let square = compose(&spec.icon, "#5fae4e", "Demo", "x", Tile::Square);
        assert!(square.contains(r#"rx="0""#));
    }

    #[test]
    fn unsafe_or_unknown_art_is_refused() {
        let mut spec = parse(GOOD).unwrap();
        spec.icon.art = r#"<image href="x.png"/><circle onload="x()" r="1"/>"#.into();
        let p = spec.icon.problems().join("\n");
        assert!(p.contains("<image>"), "{p}");
        assert!(p.contains("\"href\""), "{p}");
        assert!(p.contains("\"onload\""), "{p}");
        spec.icon.art = r#"<polygon points="1 2 3 4" fill="none"/>"#.into();
        assert!(
            spec.icon.problems().is_empty(),
            "{:?}",
            spec.icon.problems()
        );
    }

    #[test]
    fn low_contrast_ink_is_refused() {
        let mut spec = parse(GOOD).unwrap();
        spec.icon.sky = "#fff0f0".into();
        assert!(spec.icon.problems()[0].contains("needs 3:1"));
    }

    #[test]
    fn outputs_need_a_known_format() {
        let o = |path: &str, size| Output {
            path: path.into(),
            size,
        };
        assert_eq!(o("a.ico", None).format(), Ok(Format::Ico));
        assert!(o("a.png", None).format().is_err());
        assert!(o("a.svg", Some(32)).format().is_err());
        assert!(o("a.gif", None).format().is_err());
    }

    #[test]
    fn extras_get_their_own_svg() {
        let text = format!(
            "{GOOD}\n[[extra]]\nname = \"blue_eel\"\nmotif = \"an e\"\nsky = \"#178ca4\"\nart = ''\n"
        );
        let spec = parse(&text).unwrap();
        let planned = icons("sparkhill", &spec).unwrap();
        assert_eq!(planned[0].title, "Sparkhill");
        assert_eq!(planned[1].title, "Blue Eel");
        assert_eq!(planned[1].svg_file, "docs/favicon-blue_eel.svg");
    }

    #[test]
    fn plane_comes_from_project_toml() {
        assert_eq!(
            plane_of("name = \"a\"\nplane = \"dev\"\n").as_deref(),
            Some("dev")
        );
        assert!(hill_colour("product").is_some());
        assert!(hill_colour("tier").is_none());
    }
}
