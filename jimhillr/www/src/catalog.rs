//! What the site lists: the product-plane projects that opt in with
//! `showcase = true` in their `docs/project.toml`, from files the products
//! own.
//!
//! Each product keeps its public listing in its own `docs/public.toml`
//! (one file per project, so parallel PRs never collide). The plane comes
//! from its `docs/project.toml`, the icon from the jimhillr favicon system
//! (`docs/favicon.svg`, `design_system/docs/favicons.md`), and the sponsor
//! link from the portal's `sponsor/apps.toml`. Only `plane = "product"`
//! projects are shown (Jim, 2026-12-08: "should only surface our product
//! pane"), and only those in Jim's free app suite (Jim, 2026-12-08: "We
//! should include metadata in project.toml if a project should show up
//! there").

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// How far along a listing is, in words a visitor understands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    /// People use it today.
    Live,
    /// Usable now, with rough edges.
    Preview,
    /// Being built; not ready to use yet.
    Building,
    /// Designed, not started.
    Planned,
    /// On hold for now.
    Paused,
}

impl Stage {
    /// The badge text.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Stage::Live => "Live",
            Stage::Preview => "Preview",
            Stage::Building => "Building",
            Stage::Planned => "Planned",
            Stage::Paused => "Paused",
        }
    }

    /// The design system badge tone (`.ds-pill[data-tone]`).
    #[must_use]
    pub fn tone(self) -> &'static str {
        match self {
            Stage::Live => "success",
            Stage::Preview => "info",
            Stage::Building => "warning",
            Stage::Planned | Stage::Paused => "neutral",
        }
    }

    /// The CSS class suffix.
    #[must_use]
    pub fn slug(self) -> &'static str {
        match self {
            Stage::Live => "live",
            Stage::Preview => "preview",
            Stage::Building => "building",
            Stage::Planned => "planned",
            Stage::Paused => "paused",
        }
    }
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// A project's SDLC phase, from `phase` in its `docs/project.toml`: the
/// one source of truth for how far along it is (standards decision 0039,
/// `standards/docs/product-lifecycle.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Planned,
    Building,
    Preview,
    Live,
    Promoted,
    Retired,
}

impl Phase {
    /// The badge a visitor sees, or none for a retired project, which
    /// leaves the site. An on-hold project shows as paused whatever its
    /// phase, and a promoted one is simply live (on its own domain).
    #[must_use]
    pub fn stage(self, on_hold: bool) -> Option<Stage> {
        match self {
            Phase::Retired => None,
            _ if on_hold => Some(Stage::Paused),
            Phase::Planned => Some(Stage::Planned),
            Phase::Building => Some(Stage::Building),
            Phase::Preview => Some(Stage::Preview),
            Phase::Live | Phase::Promoted => Some(Stage::Live),
        }
    }
}

/// One product card as `docs/public.toml` writes it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub name: String,
    pub tagline: String,
    /// What's next, in one line.
    pub next: String,
    /// Where people use it; none while it isn't usable.
    pub url: Option<String>,
    /// The icon, relative to the project; `docs/favicon.svg` by default.
    pub icon: Option<String>,
    /// Lower comes first; unranked cards follow, by name.
    pub rank: Option<u32>,
}

/// A product's whole `docs/public.toml`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicFile {
    #[serde(default)]
    pub listing: Vec<Entry>,
}

/// One card on the site, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listing {
    /// The project folder, such as `bear_down`.
    pub project: String,
    pub entry: Entry,
    /// The badge, from the project's phase and status.
    pub stage: Stage,
    /// The icon's file name in the build output's `icons/` folder.
    pub icon_file: String,
    /// The icon's SVG; a plain hill tile when the project has none yet.
    pub icon_svg: String,
    /// The sponsor portal's app id, when the portal takes sponsorship for it.
    pub sponsor: Option<String>,
}

impl Listing {
    /// The card's sponsor link with its placement tag (`pay_core`'s
    /// `Placement`), or none.
    #[must_use]
    pub fn sponsor_link(&self, origin: &str) -> Option<String> {
        self.sponsor
            .as_ref()
            .map(|id| format!("{origin}/{id}?from=banner"))
    }
}

#[derive(Debug, Deserialize)]
struct ProjectToml {
    plane: Option<String>,
    /// Listed on the jimhillr site, part of Jim's free app suite.
    #[serde(default)]
    showcase: bool,
    /// The SDLC phase; required once a project is showcased.
    phase: Option<Phase>,
    /// `active` or `on-hold` (decision 0022).
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Apps {
    #[serde(default)]
    app: Vec<App>,
}

#[derive(Debug, Deserialize)]
struct App {
    id: String,
    project: String,
    url: String,
}

/// Every product listing in the repo at `root`, in display order.
///
/// # Errors
/// When a showcased project has no `docs/public.toml`, or one is
/// malformed, or a project outside the product plane asks to be
/// showcased, so the site never quietly drops or mislists a product.
pub fn load(root: &Path) -> anyhow::Result<Vec<Listing>> {
    let apps = load_apps(&root.join("sponsor/apps.toml"))?;
    let mut listings = Vec::new();
    for (project, stage) in product_projects(root)? {
        let dir = root.join(&project);
        let path = dir.join("docs/public.toml");
        anyhow::ensure!(
            path.is_file(),
            "{project} has showcase = true but no docs/public.toml (jimhillr/www/README.md)"
        );
        let file: PublicFile = toml::from_str(&fs::read_to_string(&path)?)
            .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
        anyhow::ensure!(
            !file.listing.is_empty(),
            "{}: no [[listing]]",
            path.display()
        );
        for (n, entry) in file.listing.into_iter().enumerate() {
            check_entry(&path, &entry)?;
            let icon_file = if n == 0 {
                format!("{project}.svg")
            } else {
                format!("{project}-{n}.svg")
            };
            let icon_path = dir.join(entry.icon.as_deref().unwrap_or("docs/favicon.svg"));
            let icon_svg = if icon_path.is_file() {
                fs::read_to_string(&icon_path)?
            } else {
                fallback_icon(&entry.name)
            };
            let sponsor = entry.url.as_ref().and_then(|url| {
                apps.iter()
                    .find(|a| a.project == project && same_url(&a.url, url))
                    .map(|a| a.id.clone())
            });
            listings.push(Listing {
                project: project.clone(),
                stage,
                entry,
                icon_file,
                icon_svg,
                sponsor,
            });
        }
    }
    listings.sort_by(|a, b| {
        (a.entry.rank.unwrap_or(u32::MAX), a.stage, &a.entry.name).cmp(&(
            b.entry.rank.unwrap_or(u32::MAX),
            b.stage,
            &b.entry.name,
        ))
    });
    Ok(listings)
}

/// The top-level folders whose `docs/project.toml` says `showcase = true`,
/// each checked to be a product-plane project with a phase, paired with
/// the badge that phase shows. Retired projects leave the site.
fn product_projects(root: &Path) -> anyhow::Result<Vec<(String, Stage)>> {
    let mut out = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let toml_path: PathBuf = entry.path().join("docs/project.toml");
        if !toml_path.is_file() {
            continue;
        }
        let project: ProjectToml = toml::from_str(&fs::read_to_string(&toml_path)?)
            .map_err(|e| anyhow::anyhow!("{}: {e}", toml_path.display()))?;
        if project.showcase {
            let name = entry.file_name().to_string_lossy().into_owned();
            anyhow::ensure!(
                project.plane.as_deref() == Some("product"),
                "{name}: showcase = true is only for product-plane projects"
            );
            let phase = project.phase.ok_or_else(|| {
                anyhow::anyhow!(
                    "{name}: showcase = true needs a phase in docs/project.toml (standards/docs/product-lifecycle.md)"
                )
            })?;
            let on_hold = project.status.as_deref() == Some("on-hold");
            if let Some(stage) = phase.stage(on_hold) {
                out.push((name, stage));
            }
        }
    }
    out.sort();
    Ok(out)
}

fn load_apps(path: &Path) -> anyhow::Result<Vec<App>> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let apps: Apps = toml::from_str(&fs::read_to_string(path)?)
        .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    Ok(apps.app)
}

fn same_url(a: &str, b: &str) -> bool {
    a.trim_end_matches('/') == b.trim_end_matches('/')
}

/// Customer words only: short lines, https links, and never a forge
/// (applications never link to GitHub, Jim 2026-12-05).
fn check_entry(path: &Path, entry: &Entry) -> anyhow::Result<()> {
    let at = path.display();
    for (field, text, max) in [
        ("name", &entry.name, 40),
        ("tagline", &entry.tagline, 110),
        ("next", &entry.next, 110),
    ] {
        anyhow::ensure!(!text.trim().is_empty(), "{at}: {field} is empty");
        anyhow::ensure!(
            text.chars().count() <= max,
            "{at}: {field} is over {max} characters"
        );
    }
    if let Some(url) = &entry.url {
        anyhow::ensure!(url.starts_with("https://"), "{at}: url must be https");
        for forge in ["github.com", "gitlab.com", "github.io"] {
            anyhow::ensure!(!url.contains(forge), "{at}: never link to a forge ({url})");
        }
    }
    if let Some(icon) = &entry.icon {
        anyhow::ensure!(
            Path::new(icon)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
                && !icon.contains(".."),
            "{at}: icon must be an .svg inside the project"
        );
    }
    Ok(())
}

/// A plain tile on the jimhillr hill with the product's initial, for a
/// product without its own icon yet.
#[must_use]
pub fn fallback_icon(name: &str) -> String {
    let initial = name
        .chars()
        .find(|c| c.is_alphanumeric())
        .map_or('?', |c| c.to_ascii_uppercase());
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"><title>{name}</title>\
<rect width=\"32\" height=\"32\" rx=\"7\" fill=\"#2f4858\"/>\
<path d=\"M0 26.5C6 22 26 22 32 26.5V25Q32 32 25 32H7Q0 32 0 25Z\" fill=\"#5fae4e\"/>\
<text x=\"16\" y=\"19\" font-family=\"system-ui,sans-serif\" font-size=\"13\" font-weight=\"700\" text-anchor=\"middle\" fill=\"#fffaf0\">{initial}</text></svg>",
        name = crate::pages::escape(name)
    )
}
