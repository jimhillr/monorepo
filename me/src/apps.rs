//! The apps the home page's projects section shows: the most complete
//! product-plane projects, read at build time from the files each product
//! owns, the same ones the public jimhillr site reads.
//!
//! A project is in when its `docs/project.toml` says `showcase = true`
//! (Jim's free app suite, the same flag the public jimhillr site reads) or
//! `profile = true` (shown only here; Jim, 2026-12-08: "The blue eel app
//! can show up in the 'me' site"), and either one is only for
//! `plane = "product"`. Its badge comes from its `phase`. Its cards come from that file
//! (`jimhillr/www/README.md` has the format) and its icon from
//! `docs/favicon.svg` (`design_system/docs/favicons.md`).

use std::fs;
use std::path::Path;

use serde::Deserialize;

/// How many apps the section shows (Jim, 2026-12-08: "the 6 most complete
/// product-plane projects").
pub const SHOWN: usize = 6;

/// How far along an app is, most complete first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Stage {
    Live,
    Preview,
    Building,
    Planned,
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

    /// The design system pill tone for its badge.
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

/// A project's SDLC phase, from `phase` in its `docs/project.toml`, the one
/// source of truth for how far along it is
/// (`standards/docs/product-lifecycle.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Phase {
    Planned,
    Building,
    Preview,
    Live,
    Promoted,
    /// Not worked on, not supported, not retired.
    OnHold,
    Retired,
}

impl Phase {
    /// The badge, or none for a retired project. On hold shows as paused, and a
    /// promoted product is simply live (on its own domain).
    fn stage(self) -> Option<Stage> {
        match self {
            Phase::Retired => None,
            Phase::Planned => Some(Stage::Planned),
            Phase::Building => Some(Stage::Building),
            Phase::Preview => Some(Stage::Preview),
            Phase::Live | Phase::Promoted => Some(Stage::Live),
            Phase::OnHold => Some(Stage::Paused),
        }
    }
}

/// One card as `docs/public.toml` writes it. Fields this site doesn't
/// show are ignored, so the public site can grow the format.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct Entry {
    name: String,
    tagline: String,
    url: Option<String>,
    /// The icon, relative to the project; `docs/favicon.svg` by default.
    icon: Option<String>,
    rank: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct PublicFile {
    #[serde(default)]
    listing: Vec<Entry>,
}

#[derive(Debug, Deserialize)]
struct ProjectFile {
    plane: Option<String>,
    phase: Option<Phase>,
    /// In Jim's free app suite, listed on the jimhillr site too.
    #[serde(default)]
    showcase: bool,
    /// Listed on this site only.
    #[serde(default)]
    profile: bool,
}

/// One app card, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct App {
    /// The project folder, such as `bear_down`.
    pub project: String,
    /// The icon's file name under `/icons/`, such as `bear_down.svg`.
    pub icon_file: String,
    pub name: String,
    pub tagline: String,
    pub stage: Stage,
    pub url: Option<String>,
    rank: Option<u32>,
    /// The icon's SVG, when the project has one.
    pub icon: Option<String>,
    /// The sponsorship portal's page for this app, such as `bear-down`,
    /// when the portal takes sponsorship for it (`sponsor/apps.toml`).
    pub sponsor: Option<String>,
}

/// One app the sponsorship portal lists in `sponsor/apps.toml`.
#[derive(Debug, Deserialize)]
struct PortalApp {
    id: String,
    project: String,
    url: String,
}

#[derive(Debug, Deserialize)]
struct PortalFile {
    #[serde(default)]
    app: Vec<PortalApp>,
}

/// The portal's apps, or none when the repo has no portal.
fn portal_apps(repo: &Path) -> anyhow::Result<Vec<PortalApp>> {
    let path = repo.join("sponsor/apps.toml");
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let file: PortalFile = toml::from_str(&fs::read_to_string(&path)?)
        .map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    Ok(file.app)
}

/// The portal page id of `project`'s app at `url`, when the portal lists it.
fn portal_page(portal: &[PortalApp], project: &str, url: Option<&str>) -> Option<String> {
    let url = url?;
    portal
        .iter()
        .find(|a| a.project == project && same_url(&a.url, url))
        .map(|a| a.id.clone())
}

/// Whether two app URLs are the same page, ignoring a trailing slash.
fn same_url(a: &str, b: &str) -> bool {
    a.trim_end_matches('/') == b.trim_end_matches('/')
}

/// The [`SHOWN`] most complete apps under `repo`: by stage, then the
/// listing's rank, then name.
///
/// # Errors
/// When a `docs/project.toml` or `docs/public.toml` can't be read or
/// parsed, a project opts in outside the product plane, or an opted-in
/// project has no `docs/public.toml` or no phase.
pub fn load(repo: &Path) -> anyhow::Result<Vec<App>> {
    let mut apps = Vec::new();
    let portal = portal_apps(repo)?;
    let mut folders: Vec<_> = fs::read_dir(repo)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join("docs/project.toml").is_file())
        .collect();
    folders.sort();
    for folder in folders {
        let Some(meta) = shown(&folder)? else {
            continue;
        };
        let public = folder.join("docs/public.toml");
        anyhow::ensure!(
            public.is_file(),
            "{} opts in to the me site but has no docs/public.toml",
            folder.display()
        );
        let file: PublicFile = toml::from_str(&fs::read_to_string(&public)?)
            .map_err(|e| anyhow::anyhow!("{}: {e}", public.display()))?;
        let project = folder
            .file_name()
            .map_or_default(|name| name.to_string_lossy().into_owned());
        let phase = meta.phase.ok_or_else(|| {
            anyhow::anyhow!("{project}: a shown product needs a phase in docs/project.toml")
        })?;
        let Some(stage) = phase.stage() else {
            continue;
        };
        let sponsor = |url: Option<&str>| portal_page(&portal, &project, url);
        apps.extend(file.listing.into_iter().map(|entry| {
            card(
                &folder,
                &project,
                stage,
                sponsor(entry.url.as_deref()),
                entry,
            )
        }));
    }
    apps.sort_by(|a, b| {
        (a.stage, a.rank.unwrap_or(u32::MAX), &a.name).cmp(&(
            b.stage,
            b.rank.unwrap_or(u32::MAX),
            &b.name,
        ))
    });
    apps.truncate(SHOWN);
    Ok(apps)
}

/// One listing entry of `project` as an app card.
fn card(folder: &Path, project: &str, stage: Stage, sponsor: Option<String>, entry: Entry) -> App {
    let icon_path = entry
        .icon
        .clone()
        .unwrap_or_else(|| "docs/favicon.svg".into());
    let icon = fs::read_to_string(folder.join(&icon_path)).ok();
    let stem = Path::new(&icon_path)
        .file_stem()
        .map_or_default(|s| s.to_string_lossy().into_owned());
    App {
        icon_file: format!("{project}-{stem}.svg"),
        project: project.to_string(),
        name: entry.name,
        tagline: entry.tagline,
        stage,
        url: entry.url,
        rank: entry.rank,
        icon,
        sponsor,
    }
}

/// The project's metadata when it opts in (`showcase` or `profile`),
/// checked to be in the product plane.
fn shown(folder: &Path) -> anyhow::Result<Option<ProjectFile>> {
    let path = folder.join("docs/project.toml");
    let text = fs::read_to_string(&path)?;
    let file: ProjectFile =
        toml::from_str(&text).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    if !(file.showcase || file.profile) {
        return Ok(None);
    }
    anyhow::ensure!(
        file.plane.as_deref() == Some("product"),
        "{}: showcase and profile are only for product-plane projects",
        path.display()
    );
    Ok(Some(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(root: &Path, name: &str, meta: &str, public: &str, icon: bool) {
        let docs = root.join(name).join("docs");
        fs::create_dir_all(&docs).ok();
        fs::write(docs.join("project.toml"), meta).ok();
        fs::write(docs.join("public.toml"), public).ok();
        if icon {
            fs::write(docs.join("favicon.svg"), "<svg/>").ok();
        }
    }

    fn card(name: &str, rank: u32) -> String {
        format!("[[listing]]\nname = \"{name}\"\ntagline = \"t\"\nnext = \"n\"\nrank = {rank}\n")
    }

    fn product(phase: &str) -> String {
        format!("plane = \"product\"\nshowcase = true\n{phase}\n")
    }

    #[test]
    fn ranks_by_phase_then_rank_and_keeps_six() {
        let root = std::env::temp_dir().join(format!("me-apps-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for (i, phase) in [
            "phase = \"building\"",
            "phase = \"live\"",
            "phase = \"preview\"",
            "phase = \"promoted\"",
            "phase = \"on-hold\"",
            "phase = \"planned\"",
            "phase = \"live\"",
        ]
        .iter()
        .enumerate()
        {
            let rank = u32::try_from(i).unwrap_or_default();
            project(
                &root,
                &format!("p{i}"),
                &if i == 3 {
                    format!("plane = \"product\"\nprofile = true\n{phase}\n")
                } else {
                    product(phase)
                },
                &card(&format!("App {i}"), rank),
                i == 1,
            );
        }
        project(&root, "tool", "plane = \"dev\"\n", &card("Tool", 0), false);
        project(
            &root,
            "gone",
            &product("phase = \"retired\""),
            &card("Gone", 0),
            false,
        );
        project(
            &root,
            "hidden",
            "plane = \"product\"\nphase = \"live\"\n",
            &card("Hidden", 0),
            false,
        );
        let apps = load(&root).unwrap_or_default();
        let names: Vec<_> = apps.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(
            names,
            ["App 1", "App 3", "App 6", "App 2", "App 0", "App 5"]
        );
        assert_eq!(apps[0].icon.as_deref(), Some("<svg/>"));
        assert_eq!(apps[1].icon, None);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn links_the_portal_page_of_the_same_app() {
        let root = std::env::temp_dir().join(format!("me-apps-sponsor-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let listing = |name: &str, url: &str| {
            format!("[[listing]]\nname = \"{name}\"\ntagline = \"t\"\nurl = \"{url}\"\n")
        };
        project(
            &root,
            "p",
            &product("phase = \"live\""),
            &format!(
                "{}{}",
                listing("Listed", "https://a.example/"),
                listing("Other", "https://b.example")
            ),
            false,
        );
        fs::create_dir_all(root.join("sponsor")).ok();
        fs::write(
            root.join("sponsor/apps.toml"),
            "[[app]]\nid = \"listed\"\nproject = \"p\"\nurl = \"https://a.example\"\n",
        )
        .ok();
        let apps = load(&root).unwrap_or_default();
        let sponsors: Vec<_> = apps.iter().map(|a| a.sponsor.as_deref()).collect();
        assert_eq!(sponsors, [Some("listed"), None]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn opting_in_outside_the_product_plane_fails() {
        let root = std::env::temp_dir().join(format!("me-apps-plane-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        project(
            &root,
            "tool",
            "plane = \"dev\"\nprofile = true\n",
            &card("Tool", 0),
            false,
        );
        assert!(load(&root).is_err_and(|e| e.to_string().contains("only for product-plane")));
        let _ = fs::remove_dir_all(&root);
    }
}
