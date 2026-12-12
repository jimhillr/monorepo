//! Jim's work priorities, `genai/priorities.toml` (genai decision 0002), as
//! pane reads and edits them.
//!
//! The repo file is the source of truth. The snapshot parses it into a
//! [`Priorities`] at build time; the Priorities page lets Jim change each
//! project's setting, checks the per-half caps with [`Priorities::errors`]
//! (the same rules as `chores priorities --check`), and writes the whole
//! file back with [`Priorities::to_toml`], which a pull request then lands.
//! The crate has no TOML library, so it compiles to wasm unchanged; the
//! snapshot's tests parse every rendered file back with one.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::backlog::Half;

/// Where the file lives, from the repo root.
pub const PATH: &str = "genai/priorities.toml";

/// A project's setting in the file. Projects not listed are active.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "status", content = "usage")]
pub enum Setting {
    /// Not listed: an even share of its half's unallocated usage.
    #[default]
    Active,
    /// `usage = N`: N% of all usage, worked first.
    Focus(u32),
    /// `status = "low"`: in-flight work finishes, priority fixes only.
    Low,
    /// `status = "hold"`: nothing at all.
    Hold,
}

impl Setting {
    /// The word pane shows and the select uses.
    pub fn name(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Focus(_) => "focus",
            Self::Low => "low",
            Self::Hold => "hold",
        }
    }

    /// The setting a select value names, with `usage` for `focus`.
    pub fn from_name(name: &str, usage: u32) -> Option<Self> {
        match name {
            "active" => Some(Self::Active),
            "focus" => Some(Self::Focus(usage)),
            "low" => Some(Self::Low),
            "hold" => Some(Self::Hold),
            _ => None,
        }
    }

    /// The usage percentage, 0 unless focus.
    pub fn usage(self) -> u32 {
        match self {
            Self::Focus(u) => u,
            _ => 0,
        }
    }
}

/// One `[[project]]` entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// A top-level folder.
    pub name: String,
    pub setting: Setting,
    /// `YYYY-MM-DD`: after this day the entry no longer applies.
    #[serde(default)]
    pub until: Option<String>,
    #[serde(default)]
    pub max_threads: Option<u32>,
    /// Why, with who said it and when.
    #[serde(default)]
    pub note: Option<String>,
}

impl Entry {
    /// The setting on `today` (`YYYY-MM-DD`): active once `until` passed.
    pub fn setting_on(&self, today: &str) -> Setting {
        if self.until.as_deref().is_some_and(|u| u < today) {
            Setting::Active
        } else {
            self.setting
        }
    }
}

/// The whole file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Priorities {
    /// `YYYY-MM-DD` Jim last changed it.
    #[serde(default)]
    pub updated: Option<String>,
    /// `YYYY-MM-DD` after which pane asks Jim to confirm or change it.
    #[serde(default)]
    pub review_by: Option<String>,
    /// The product share of all usage; other work gets the rest.
    pub product: u32,
    pub spikes_product: u32,
    pub spikes_other: u32,
    #[serde(default)]
    pub projects: Vec<Entry>,
}

/// Every top-level project pane can set, with its half and the issue files
/// an agent could pick now, so the page can show weeks to finish.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRef {
    pub name: String,
    pub half: Half,
    #[serde(default)]
    pub workable: u32,
}

/// What the snapshot carries for the Priorities page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrioritiesPage {
    /// The file on the snapshot's commit, or `None` when it is missing or
    /// doesn't parse (the audit reports that).
    #[serde(default)]
    pub file: Option<Priorities>,
    /// Every project, listed in the file or not, by name.
    #[serde(default)]
    pub projects: Vec<ProjectRef>,
}

/// One half's percentages against its cap.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HalfUse {
    /// The half's share of all usage.
    pub cap: u32,
    /// Its spikes percentage.
    pub spikes: u32,
    /// The sum of its focus projects' usage.
    pub focus: u32,
}

impl HalfUse {
    pub fn used(self) -> u32 {
        self.focus + self.spikes
    }

    /// What is left for active projects, or 0 when over the cap.
    pub fn unallocated(self) -> u32 {
        self.cap.saturating_sub(self.used())
    }

    pub fn over(self) -> bool {
        self.used() > self.cap
    }
}

impl Priorities {
    pub fn entry(&self, name: &str) -> Option<&Entry> {
        self.projects.iter().find(|e| e.name == name)
    }

    /// The share of all usage a half gets.
    pub fn cap(&self, half: Half) -> u32 {
        match half {
            Half::Product => self.product,
            Half::Other => 100u32.saturating_sub(self.product),
        }
    }

    pub fn spikes(&self, half: Half) -> u32 {
        match half {
            Half::Product => self.spikes_product,
            Half::Other => self.spikes_other,
        }
    }

    /// One half's use against its cap. `half_of` says which half a project
    /// is in.
    pub fn half_use(&self, half: Half, half_of: &dyn Fn(&str) -> Half) -> HalfUse {
        HalfUse {
            cap: self.cap(half),
            spikes: self.spikes(half),
            focus: self
                .projects
                .iter()
                .filter(|e| half_of(&e.name) == half)
                .map(|e| e.setting.usage())
                .sum(),
        }
    }

    /// Set a project's setting, adding or removing its entry. Setting a
    /// project active drops its entry; a note or `until` it had goes too,
    /// since they explained a setting that no longer exists.
    pub fn set(
        &mut self,
        name: &str,
        setting: Setting,
        until: Option<String>,
        note: Option<String>,
    ) {
        let at = self.projects.iter().position(|e| e.name == name);
        match (at, setting) {
            (Some(at), Setting::Active) => {
                self.projects.remove(at);
            }
            (None, Setting::Active) => {}
            (Some(at), s) => {
                let e = &mut self.projects[at];
                e.setting = s;
                e.until = until;
                e.note = note;
            }
            (None, s) => self.projects.push(Entry {
                name: name.to_owned(),
                setting: s,
                until,
                max_threads: None,
                note,
            }),
        }
    }

    /// The rule breaks `chores priorities --check` fails on (PRI-001):
    /// values out of range, duplicates, and a half over its cap.
    pub fn errors(&self, half_of: &dyn Fn(&str) -> Half) -> Vec<String> {
        let mut out = Vec::new();
        if self.product > 100 {
            out.push(format!(
                "The product share, {}%, is over 100%.",
                self.product
            ));
        }
        for (i, e) in self.projects.iter().enumerate() {
            if self.projects[..i].iter().any(|p| p.name == e.name) {
                out.push(format!("{} is listed twice.", e.name));
            }
            if e.name.is_empty() || e.name.contains('/') {
                out.push(format!("{:?} is not a top-level folder name.", e.name));
            }
            if let Setting::Focus(u) = e.setting
                && (u == 0 || u > 100)
            {
                out.push(format!("{} has usage {u}%: use 1 to 100.", e.name));
            }
            if e.max_threads == Some(0) {
                out.push(format!("{} has max_threads = 0.", e.name));
            }
            if let Some(u) = &e.until
                && !is_day(u)
            {
                out.push(format!("{} has until {u:?}: use YYYY-MM-DD.", e.name));
            }
        }
        for half in [Half::Product, Half::Other] {
            let u = self.half_use(half, half_of);
            if u.over() {
                out.push(format!(
                    "{} is over its cap: {}% of focus projects plus {}% spikes is {}%, over {}%.",
                    half.label(),
                    u.focus,
                    u.spikes,
                    u.used(),
                    u.cap
                ));
            }
        }
        out
    }

    /// The file's text: a fixed header, then each half's projects with a
    /// comment summing its percentages, so the arithmetic never goes stale.
    /// Entries keep their order within each half.
    pub fn to_toml(&self, half_of: &dyn Fn(&str) -> Half) -> String {
        let mut out = String::from(HEADER);
        if let Some(d) = &self.updated {
            let _ = writeln!(out, "updated = {d}");
        }
        if let Some(d) = &self.review_by {
            let _ = writeln!(out, "review_by = {d}");
        }
        let _ = write!(
            out,
            "\n[split]\nproduct = {} # % of usage for product work; other work gets the rest\n",
            self.product
        );
        let _ = write!(
            out,
            "\n[spikes] # % of usage for spikes, counted inside each half's cap\nproduct = {}\nother = {}\n",
            self.spikes_product, self.spikes_other
        );
        for half in [Half::Product, Half::Other] {
            let u = self.half_use(half, half_of);
            let parts: Vec<String> = self
                .projects
                .iter()
                .filter(|e| half_of(&e.name) == half)
                .filter_map(|e| match e.setting {
                    Setting::Focus(n) => Some(n.to_string()),
                    _ => None,
                })
                .chain(std::iter::once(format!("{} spikes", u.spikes)))
                .collect();
            let _ = write!(
                out,
                "\n# {} ({}%): {} = {}; the other {}% is shared by its active projects with work to do.\n",
                half.label(),
                u.cap,
                parts.join(" + "),
                u.used(),
                u.unallocated()
            );
            for e in self.projects.iter().filter(|e| half_of(&e.name) == half) {
                out.push_str(&entry_toml(e));
            }
        }
        out
    }
}

const HEADER: &str = "\
# Jim's work priorities: how agent effort splits across projects (genai
# decision 0002). Format, statuses and caps: genai/docs/priorities.md.
# Every number is a percentage of the week's Claude usage. Change it by a
# PR that quotes Jim, or from pane's Priorities page; only a human approval
# lands it (a protected path). The comments are written by pane
# (pane/model/src/priorities.rs), so keep notes in each entry's `note`.
# `chores priorities` shows the table; `chores priorities --check` checks it.
";

fn entry_toml(e: &Entry) -> String {
    let mut out = format!("\n[[project]]\nname = {}\n", quote(&e.name));
    match e.setting {
        Setting::Focus(u) => {
            let _ = writeln!(out, "usage = {u}");
        }
        Setting::Low => out.push_str("status = \"low\"\n"),
        Setting::Hold => out.push_str("status = \"hold\"\n"),
        Setting::Active => {}
    }
    if let Some(u) = &e.until {
        let _ = writeln!(out, "until = {u}");
    }
    if let Some(m) = e.max_threads {
        let _ = writeln!(out, "max_threads = {m}");
    }
    if let Some(n) = &e.note {
        let _ = writeln!(out, "note = {}", quote(n));
    }
    out
}

/// A TOML basic string.
pub fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if c.is_control() => {
                let _ = write!(out, "\\u{:04X}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// True for a `YYYY-MM-DD` day (digits in the right places; the month and
/// day ranges are checked too).
pub fn is_day(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    let digits = |r: std::ops::Range<usize>| b[r].iter().all(u8::is_ascii_digit);
    if !(digits(0..4) && digits(5..7) && digits(8..10)) {
        return false;
    }
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// Weeks of all Claude usage `workable` issues take at `usage` percent of
/// `threads_a_week` threads, one thread per issue; `None` at 0%.
pub fn weeks_to_finish(workable: u32, usage: u32, threads_a_week: u32) -> Option<f64> {
    let rate = f64::from(threads_a_week) * f64::from(usage) / 100.0;
    (rate > 0.0).then(|| f64::from(workable) / rate)
}

/// One line per project whose setting differs between `before` and
/// `after`, such as `bear_down: focus 20% -> focus 25%`, for the PR and
/// the page.
pub fn changes(before: &Priorities, after: &Priorities) -> Vec<String> {
    let mut names: Vec<&str> = before
        .projects
        .iter()
        .chain(&after.projects)
        .map(|e| e.name.as_str())
        .collect();
    let mut seen = Vec::new();
    names.retain(|n| {
        let fresh = !seen.contains(n);
        seen.push(n);
        fresh
    });
    let describe = |p: &Priorities, n: &str| -> String {
        p.entry(n).map_or_else(
            || "active".to_owned(),
            |e| {
                let mut s = match e.setting {
                    Setting::Focus(u) => format!("focus {u}%"),
                    other => other.name().to_owned(),
                };
                if let Some(u) = &e.until {
                    let _ = write!(s, " until {u}");
                }
                s
            },
        )
    };
    names
        .into_iter()
        .filter_map(|n| {
            let (a, b) = (describe(before, n), describe(after, n));
            let note_changed = before.entry(n).and_then(|e| e.note.as_ref())
                != after.entry(n).and_then(|e| e.note.as_ref());
            if a != b {
                Some(format!("{n}: {a} -> {b}"))
            } else if note_changed && after.entry(n).is_some() {
                Some(format!("{n}: note changed"))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn half_of(n: &str) -> Half {
        if n == "app" || n == "game" {
            Half::Product
        } else {
            Half::Other
        }
    }

    fn sample() -> Priorities {
        Priorities {
            updated: Some("2026-12-08".into()),
            review_by: Some("2026-12-22".into()),
            product: 50,
            spikes_product: 5,
            spikes_other: 5,
            projects: vec![
                Entry {
                    name: "app".into(),
                    setting: Setting::Focus(20),
                    note: Some("Top \"priority\"".into()),
                    ..Entry::default()
                },
                Entry {
                    name: "tool".into(),
                    setting: Setting::Focus(10),
                    ..Entry::default()
                },
                Entry {
                    name: "game".into(),
                    setting: Setting::Hold,
                    until: Some("2026-12-31".into()),
                    ..Entry::default()
                },
            ],
        }
    }

    #[test]
    fn sums_each_half_against_its_cap() {
        let p = sample();
        let product = p.half_use(Half::Product, &half_of);
        assert_eq!(
            (product.cap, product.used(), product.unallocated()),
            (50, 25, 25)
        );
        let other = p.half_use(Half::Other, &half_of);
        assert_eq!((other.cap, other.used()), (50, 15));
        assert_eq!(p.errors(&half_of), Vec::<String>::new());
    }

    #[test]
    fn a_half_over_its_cap_is_an_error() {
        let mut p = sample();
        p.set("app", Setting::Focus(46), None, None);
        let errors = p.errors(&half_of);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("Product work is over its cap: 46%"));
    }

    #[test]
    fn bad_values_are_errors() {
        let mut p = sample();
        p.set("tool", Setting::Focus(0), Some("2026-13-01".into()), None);
        p.projects.push(Entry {
            name: "a/b".into(),
            setting: Setting::Low,
            max_threads: Some(0),
            ..Entry::default()
        });
        assert_eq!(p.errors(&half_of).len(), 4);
    }

    #[test]
    fn set_adds_changes_and_removes_entries() {
        let mut p = sample();
        p.set("new", Setting::Low, None, Some("Why".into()));
        assert_eq!(p.entry("new").map(|e| e.setting), Some(Setting::Low));
        p.set("app", Setting::Focus(25), None, None);
        assert_eq!(p.entry("app").map(|e| e.setting), Some(Setting::Focus(25)));
        p.set("tool", Setting::Active, None, None);
        assert!(p.entry("tool").is_none());
        p.set("absent", Setting::Active, None, None);
        assert_eq!(p.projects.len(), 3);
    }

    #[test]
    fn until_expires_an_entry() {
        let p = sample();
        let game = p.entry("game").cloned().unwrap_or_default();
        assert_eq!(game.setting_on("2026-12-31"), Setting::Hold);
        assert_eq!(game.setting_on("2027-01-01"), Setting::Active);
    }

    #[test]
    fn renders_halves_with_their_sums() {
        let text = sample().to_toml(&half_of);
        assert!(text.contains("updated = 2026-12-08\nreview_by = 2026-12-22\n"));
        assert!(text.contains("# Product work (50%): 20 + 5 spikes = 25; the other 25% is shared"));
        assert!(text.contains("# Other work (50%): 10 + 5 spikes = 15; the other 35%"));
        assert!(text.contains(
            "[[project]]\nname = \"app\"\nusage = 20\nnote = \"Top \\\"priority\\\"\"\n"
        ));
        assert!(text.contains("name = \"game\"\nstatus = \"hold\"\nuntil = 2026-12-31\n"));
        // Product entries come before the other half's.
        let app = text.find("\"app\"").unwrap_or(usize::MAX);
        let tool = text.find("\"tool\"").unwrap_or(0);
        assert!(app < tool);
    }

    #[test]
    fn quotes_toml_strings() {
        assert_eq!(quote("a\\b\n\u{1}"), "\"a\\\\b\\n\\u0001\"");
    }

    #[test]
    fn checks_days() {
        assert!(is_day("2026-12-12"));
        assert!(!is_day("2026-1-12"));
        assert!(!is_day("2026-00-12"));
        assert!(!is_day("2026-12-1x"));
    }

    #[test]
    fn weeks_at_a_usage() {
        assert_eq!(weeks_to_finish(12, 20, 60), Some(1.0));
        assert_eq!(weeks_to_finish(12, 0, 60), None);
    }

    #[test]
    fn lists_changes() {
        let before = sample();
        let mut after = before.clone();
        after.set(
            "app",
            Setting::Focus(25),
            None,
            Some("Top \"priority\"".into()),
        );
        after.set("tool", Setting::Active, None, None);
        after.set("new", Setting::Hold, Some("2027-01-31".into()), None);
        after.set(
            "game",
            Setting::Hold,
            Some("2026-12-31".into()),
            Some("Paused".into()),
        );
        assert_eq!(
            changes(&before, &after),
            vec![
                "app: focus 20% -> focus 25%",
                "tool: focus 10% -> active",
                "game: note changed",
                "new: active -> hold until 2027-01-31",
            ]
        );
    }

    #[test]
    fn setting_names_round_trip() {
        for s in [
            Setting::Active,
            Setting::Focus(7),
            Setting::Low,
            Setting::Hold,
        ] {
            assert_eq!(Setting::from_name(s.name(), 7), Some(s));
        }
        assert_eq!(Setting::from_name("soon", 1), None);
    }
}
