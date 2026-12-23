//! The token files as written: `tokens/base.toml`, `tokens/modes.toml`,
//! `tokens/pairs.toml`, `tokens/themes/*.toml` and apps' `design/theme.toml`.

use serde::Deserialize;
use std::collections::BTreeMap;

/// Every semantic colour token, in the order the outputs list them.
pub const COLOR_TOKENS: &[&str] = &[
    "bg",
    "surface",
    "surface-raised",
    "border",
    "border-strong",
    "text",
    "text-muted",
    "link",
    "accent",
    "accent-hover",
    "accent-soft",
    "on-accent",
    "focus",
    "success",
    "on-success",
    "warning",
    "on-warning",
    "danger",
    "on-danger",
    "info",
    "on-info",
    "health-good",
    "health-watch",
    "health-critical",
    "health-unknown",
    "hero",
    "on-hero",
    "data-1",
    "data-2",
    "data-3",
    "data-4",
    "data-5",
    "data-6",
    "data-7",
    "data-8",
];

/// A colour token's CSS custom property. The runway bar's health colours are
/// `--ds-health-<level>` (degradation.md); every other colour is
/// `--ds-color-<token>`.
pub fn css_property(token: &str) -> String {
    if token.starts_with("health-") {
        format!("--ds-{token}")
    } else {
        format!("--ds-color-{token}")
    }
}

/// Every semantic token that isn't a colour and is written in `base.toml`
/// (fonts come from `[fonts]`, text sizes from `[type]`).
pub const OTHER_TOKENS: &[&str] = &[
    "leading-body",
    "leading-heading",
    "weight-body",
    "weight-strong",
    "weight-display",
    "tracking-display",
    "tracking-eyebrow",
    "text-display",
    "text-stat",
    "space-0",
    "space-1",
    "space-2",
    "space-3",
    "space-4",
    "space-5",
    "space-6",
    "space-7",
    "space-8",
    "radius-sm",
    "radius-md",
    "radius-lg",
    "radius-xl",
    "radius-pill",
    "shadow-1",
    "shadow-2",
    "shadow-3",
    "border-width",
    "blur-glass",
    "focus-width",
    "focus-offset",
    "target-min",
    "motion-fast",
    "motion-slow",
    "ease",
    "ease-spring",
];

/// The type scale's step names, from two steps below the base to four above.
pub const TEXT_STEPS: &[(&str, i32)] = &[
    ("text-xs", -2),
    ("text-sm", -1),
    ("text-base", 0),
    ("text-lg", 1),
    ("text-xl", 2),
    ("text-2xl", 3),
    ("text-3xl", 4),
];

/// The tokens a custom app theme may change besides colours and fonts.
pub fn custom_may_override(token: &str) -> bool {
    token.starts_with("radius-") || token.starts_with("shadow-")
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fonts {
    pub heading: Option<String>,
    pub body: Option<String>,
    pub mono: Option<String>,
    /// Big display type: scoreboard numbers, hero headlines, wordmarks.
    pub display: Option<String>,
}

impl Fonts {
    pub fn tokens(&self) -> impl Iterator<Item = (&'static str, &String)> {
        [
            ("font-heading", &self.heading),
            ("font-body", &self.body),
            ("font-mono", &self.mono),
            ("font-display", &self.display),
        ]
        .into_iter()
        .filter_map(|(k, v)| v.as_ref().map(|v| (k, v)))
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeScale {
    /// Base font size in rem.
    pub base: Option<f64>,
    /// Ratio between steps.
    pub ratio: Option<f64>,
}

/// `tokens/base.toml`: the values every theme starts from.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Base {
    #[serde(rename = "type")]
    pub type_scale: TypeScale,
    pub fonts: Fonts,
    pub tokens: BTreeMap<String, String>,
}

/// `tokens/modes.toml`: what accessible mode changes in every theme.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Modes {
    pub accessible: AccessibleRules,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessibleRules {
    #[serde(rename = "type", default)]
    pub type_scale: TypeScale,
    #[serde(default)]
    pub fonts: Fonts,
    #[serde(default)]
    pub tokens: BTreeMap<String, String>,
}

/// `tokens/pairs.toml`: which foreground sits on which background.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pairs {
    pub pair: Vec<PairRule>,
    pub data: DataRule,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PairRule {
    pub fg: Vec<String>,
    pub bg: Vec<String>,
    /// Minimum WCAG ratio in standard mode.
    pub min: f64,
    /// Minimum WCAG ratio in accessible mode.
    pub accessible: f64,
    pub why: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataRule {
    pub tokens: Vec<String>,
    pub on: Vec<String>,
    pub min: f64,
    pub accessible: f64,
    /// Smallest OKLab distance between any two data colours, normal vision.
    pub min_distance: f64,
    /// In accessible mode, the smallest distance under every simulated
    /// form of colour blindness too.
    pub accessible_distance: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    Light,
    Dark,
}

impl Scheme {
    pub const ALL: [Scheme; 2] = [Scheme::Light, Scheme::Dark];
    pub fn name(self) -> &'static str {
        match self {
            Scheme::Light => "light",
            Scheme::Dark => "dark",
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SchemeColors {
    #[serde(default)]
    pub color: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AccessibleColors {
    #[serde(default)]
    pub light: SchemeColors,
    #[serde(default)]
    pub dark: SchemeColors,
}

impl AccessibleColors {
    pub fn scheme(&self, s: Scheme) -> &SchemeColors {
        match s {
            Scheme::Light => &self.light,
            Scheme::Dark => &self.dark,
        }
    }
}

/// A theme file: one of the six standard themes, or an app's custom theme
/// (which names the standard theme it `extends`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeFile {
    pub name: String,
    pub label: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Custom app themes only: the standard theme this one builds on.
    #[serde(default)]
    pub extends: Option<String>,
    /// Custom app themes only: the schemes it has (default both).
    #[serde(default)]
    pub schemes: Option<Vec<Scheme>>,
    /// Custom app themes only: whether the app also offers the standard themes.
    #[serde(default)]
    pub offer_standard: Option<bool>,
    /// Custom app themes only: also write `design/theme.rs` (for games).
    #[serde(default)]
    pub rust: Option<bool>,
    #[serde(rename = "type", default)]
    pub type_scale: TypeScale,
    #[serde(default)]
    pub fonts: Fonts,
    #[serde(default)]
    pub tokens: BTreeMap<String, String>,
    #[serde(default)]
    pub primitives: BTreeMap<String, String>,
    #[serde(default)]
    pub light: SchemeColors,
    #[serde(default)]
    pub dark: SchemeColors,
    #[serde(default)]
    pub accessible: AccessibleColors,
    /// App themes only: variants such as one per team, keyed by id.
    #[serde(default)]
    pub variants: BTreeMap<String, Variant>,
}

impl ThemeFile {
    pub fn scheme(&self, s: Scheme) -> &SchemeColors {
        match s {
            Scheme::Light => &self.light,
            Scheme::Dark => &self.dark,
        }
    }

    pub fn schemes(&self) -> Vec<Scheme> {
        self.schemes.clone().unwrap_or_else(|| Scheme::ALL.to_vec())
    }
}

/// The colour tokens a team (or brand) variant of an app theme may set: the
/// accent family and the hero band, nothing that changes the page itself.
pub const VARIANT_TOKENS: &[&str] = &[
    "accent",
    "accent-hover",
    "accent-soft",
    "on-accent",
    "focus",
    "link",
    "hero",
    "on-hero",
];

/// One `[variants.<id>]` table of an app theme: a second accent, such as a
/// team's colours, switched with `data-variant="<id>"` on `<html>`.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variant {
    pub label: String,
    #[serde(default)]
    pub primitives: BTreeMap<String, String>,
    #[serde(default)]
    pub light: SchemeColors,
    #[serde(default)]
    pub dark: SchemeColors,
    #[serde(default)]
    pub accessible: AccessibleColors,
}

impl Variant {
    pub fn scheme(&self, s: Scheme) -> &SchemeColors {
        match s {
            Scheme::Light => &self.light,
            Scheme::Dark => &self.dark,
        }
    }

    /// The variant as a theme layer that resolves on top of its theme.
    pub fn layer(&self, theme: &ThemeFile, id: &str) -> ThemeFile {
        ThemeFile {
            name: format!("{}:{id}", theme.name),
            label: self.label.clone(),
            description: None,
            extends: None,
            schemes: None,
            offer_standard: None,
            rust: None,
            type_scale: TypeScale::default(),
            fonts: Fonts::default(),
            tokens: BTreeMap::new(),
            primitives: self.primitives.clone(),
            light: self.light.clone(),
            dark: self.dark.clone(),
            accessible: self.accessible.clone(),
            variants: BTreeMap::new(),
        }
    }
}
