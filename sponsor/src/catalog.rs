//! `apps.toml` and `seats.toml`: which apps take sponsorship and which
//! payment seats are on. Both are compiled into the Worker, so a change is a
//! reviewed PR and a deploy, never a live edit (risk decision 0003).

use pay_core::{AppId, Limits};
use serde::Deserialize;

/// The committed `apps.toml`.
pub const APPS_TOML: &str = include_str!("../apps.toml");
/// The committed `seats.toml`.
pub const SEATS_TOML: &str = include_str!("../seats.toml");

/// One app that takes sponsorship.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct App {
    pub id: AppId,
    /// Its name as people know it, such as "Bear Down".
    pub name: String,
    /// Its folder in the repo, for the ledger.
    pub project: String,
    /// Where the app lives.
    pub url: String,
    /// One line on what it is, in customer words.
    pub blurb: String,
    /// Its `design_system` theme, set as `data-theme` on its pages.
    pub theme: String,
    /// The theme's generated CSS, from the repo root, when the theme is
    /// the app's own rather than one in `design_system/dist/tokens.css`.
    /// Served at `/themes/<id>.css`.
    #[serde(default)]
    pub theme_css: Option<String>,
}

impl App {
    /// Where its theme's style sheet is served, when it has its own.
    #[must_use]
    pub fn theme_sheet(&self) -> Option<String> {
        self.theme_css
            .as_ref()
            .map(|_| format!("/themes/{}.css", self.id))
    }

    /// Where its icon is served.
    #[must_use]
    pub fn icon(&self) -> String {
        format!("/icons/{}.svg", self.id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Catalog {
    #[serde(rename = "app")]
    pub apps: Vec<App>,
}

impl Catalog {
    /// # Errors
    /// When the TOML is malformed, an id isn't a slug, an id repeats, or a
    /// URL isn't https.
    pub fn parse(text: &str) -> Result<Self, String> {
        let catalog: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut seen = std::collections::BTreeSet::new();
        for app in &catalog.apps {
            if !seen.insert(app.id.as_str()) {
                return Err(format!("app {} is listed twice", app.id));
            }
            if !app.url.starts_with("https://") {
                return Err(format!("app {} has a non-https url", app.id));
            }
            if app.theme.is_empty()
                || !app
                    .theme
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            {
                return Err(format!("app {} has a bad theme name", app.id));
            }
        }
        Ok(catalog)
    }

    /// The committed catalog.
    ///
    /// # Errors
    /// When `apps.toml` is invalid (its test fails first).
    pub fn committed() -> Result<Self, String> {
        Self::parse(APPS_TOML)
    }

    #[must_use]
    pub fn find(&self, id: &str) -> Option<&App> {
        self.apps.iter().find(|a| a.id.as_str() == id)
    }
}

/// A seat's state (REL-104).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SeatState {
    Named,
    Designed,
    Ready,
    On,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SeatEntry {
    pub state: SeatState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct SeatLimits {
    pub min_cents: i64,
    pub max_cents: i64,
    pub disputes_per_30_days: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Seats {
    pub stripe: SeatEntry,
    pub polar: SeatEntry,
    pub btcpay: SeatEntry,
    pub limits: SeatLimits,
}

impl Seats {
    /// # Errors
    /// When the TOML is malformed or the limits make no sense.
    pub fn parse(text: &str) -> Result<Self, String> {
        let seats: Self = toml::from_str(text).map_err(|e| e.to_string())?;
        let l = seats.limits;
        if l.min_cents < 100 || l.max_cents < l.min_cents {
            return Err("limits: need 100 <= min_cents <= max_cents".to_owned());
        }
        Ok(seats)
    }

    /// The committed seats.
    ///
    /// # Errors
    /// When `seats.toml` is invalid (its test fails first).
    pub fn committed() -> Result<Self, String> {
        Self::parse(SEATS_TOML)
    }

    #[must_use]
    pub fn limits(&self) -> Limits {
        Limits {
            min_cents: self.limits.min_cents,
            max_cents: self.limits.max_cents,
        }
    }

    /// Whether Stripe may take payments (its key must also be set).
    #[must_use]
    pub fn stripe_on(&self) -> bool {
        self.stripe.state == SeatState::On
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committed_files_are_valid() -> Result<(), String> {
        let catalog = Catalog::committed()?;
        assert!(catalog.find("bear-down").is_some());
        assert!(catalog.find("nope").is_none());
        let seats = Seats::committed()?;
        assert_eq!(seats.limits().min_cents, 500);
        Ok(())
    }

    #[test]
    fn every_app_names_a_project_in_the_repo() -> Result<(), String> {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        for app in Catalog::committed()?.apps {
            let path = format!("{root}/{}", app.project);
            assert!(std::path::Path::new(&path).is_dir(), "{} -> {path}", app.id);
        }
        Ok(())
    }

    #[test]
    #[expect(clippy::disallowed_methods, reason = "reads the theme files it checks")]
    fn every_theme_exists_and_its_files_are_copied() -> Result<(), String> {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        let read = |path: &str| {
            std::fs::read_to_string(format!("{root}/{path}")).map_err(|e| format!("{path}: {e}"))
        };
        let tokens = read("design_system/dist/tokens.css")?;
        let mise = read("sponsor/mise.toml")?;
        assert!(tokens.contains(r#"[data-theme="jimhillr"]"#));
        for app in Catalog::committed()?.apps {
            let selector = format!(r#"[data-theme="{}"]"#, app.theme);
            let sheet = match &app.theme_css {
                Some(path) => {
                    let copy = format!("cp ../{path} public/themes/{}.css", app.id);
                    assert!(mise.contains(&copy), "mise.toml lacks `{copy}`");
                    read(path)?
                }
                None => tokens.clone(),
            };
            assert!(sheet.contains(&selector), "{} has no {selector}", app.id);
            let icon = format!(
                "cp ../{}/docs/favicon.svg public/icons/{}.svg",
                app.project, app.id
            );
            assert!(mise.contains(&icon), "mise.toml lacks `{icon}`");
        }
        Ok(())
    }

    #[test]
    fn refuses_bad_catalogs() {
        let twice =
            "[[app]]\nid='a'\nname='A'\nproject='a'\nurl='https://a'\nblurb='x'\ntheme='x'\n";
        assert!(Catalog::parse(&format!("{twice}{twice}")).is_err());
        assert!(Catalog::parse(&twice.replace("https", "http")).is_err());
        assert!(Catalog::parse(&twice.replace("id='a'", "id='A'")).is_err());
        assert!(Catalog::parse(&twice.replace("theme='x'", "theme='X y'")).is_err());
    }

    #[test]
    fn refuses_bad_limits() {
        let bad = SEATS_TOML.replace("min_cents = 500", "min_cents = 50");
        assert!(Seats::parse(&bad).is_err());
    }
}
