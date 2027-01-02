//! What is certain for the guide's team, above any odds (BEAR-024, decision
//! 0024): what it has clinched and its magic numbers. The CLI works them out
//! from results and tiebreakers and writes the words
//! (`cli/src/clinch/entry.rs`); `cli/src/clinch/html.rs` draws the same
//! section before the app runs.

use dioxus::prelude::*;
use serde::Deserialize;

use crate::pick_words::NoSide;

/// The guide's `clinch` section (`docs/rooting-json.md`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Clinch {
    pub goals: Vec<GoalEntry>,
    /// This week's games that have a side by the rules alone.
    #[serde(default)]
    pub moves: Vec<Move>,
    /// The games proven unable to change the seed the team ends on.
    #[serde(default)]
    pub cannot_matter: Vec<String>,
    /// The games proven able to, with no side in `moves`.
    #[serde(default)]
    pub can_matter: Vec<String>,
    /// The same in a guide written before `moves`.
    #[serde(default)]
    pub helps: Vec<Move>,
    #[serde(default)]
    pub rule: Option<String>,
    /// Where a magic number is defined.
    #[serde(default)]
    pub rule_url: Option<String>,
}

/// One row: the playoffs, or the division with the seed it brings.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct GoalEntry {
    pub goal: String,
    pub title: String,
    /// `clinched`, `open` or `out`.
    pub state: String,
    pub value: String,
    /// The magic number, when the row has one.
    #[serde(default)]
    pub number: Option<u32>,
    /// The row's one line. Missing in an older guide, where `lines` has it.
    #[serde(default)]
    pub short: Option<String>,
    /// A second line, when `short` leaves ways out.
    #[serde(default)]
    pub more: Option<String>,
    /// What the details say first.
    #[serde(default)]
    pub lines: Vec<String>,
    #[serde(default)]
    pub ways_title: String,
    #[serde(default)]
    pub ways: Vec<String>,
    /// Every way to clinch it, when the line doesn't say it all.
    #[serde(default)]
    pub every: Vec<WayEntry>,
    /// The ways that could come down to strength of victory.
    #[serde(default)]
    pub maybe: Option<Maybe>,
    #[serde(default)]
    pub note: Option<String>,
}

/// One way to clinch, among the details.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct WayEntry {
    pub title: String,
    #[serde(default)]
    pub why: Option<String>,
    #[serde(default)]
    pub strength: Vec<StrengthEntry>,
}

/// Where a team's strength of victory is and can still end.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct StrengthEntry {
    pub team: String,
    pub now: String,
    pub low: String,
    pub high: String,
}

/// Results after which strength of victory could go either way.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Maybe {
    pub title: String,
    pub ways: Vec<String>,
    /// Both teams' strength of victory in each of `ways`.
    #[serde(default)]
    pub strength: Vec<Vec<StrengthEntry>>,
    /// When each of `ways` ends exactly level on it, empty where it can't.
    #[serde(default)]
    pub level: Vec<String>,
    /// Both teams' strength of schedule, where strength of victory is sure
    /// to end level.
    #[serde(default)]
    pub strength_of_schedule: Vec<Vec<StrengthEntry>>,
    /// What strength of schedule says when it does.
    #[serde(default)]
    pub schedule: Option<String>,
}

/// A game this week with a side by the rules alone.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Move {
    pub id: String,
    pub root_for: String,
    pub line: String,
    /// The goal on the other side, when there is one.
    #[serde(default)]
    pub note: Option<String>,
    /// What is proven of the side, for "Why it matters".
    #[serde(default)]
    pub proven: Option<String>,
    /// Said when some finish has the other side better for the same goal.
    #[serde(default)]
    pub depends: Option<String>,
    /// `strength` when it moves strength of victory only, `proven` when it
    /// moves neither.
    #[serde(default)]
    pub decided_by: String,
    /// What each goal still needs after either result (`live_numbers.rs`).
    #[serde(default)]
    pub scenarios: Vec<Scenario>,
}

/// One goal's side in a game. The ledgers are missing where the results
/// weren't played out.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Scenario {
    pub goal: String,
    #[serde(default)]
    pub if_home_wins: Option<Ledger>,
    #[serde(default)]
    pub if_away_wins: Option<Ledger>,
    #[serde(default)]
    pub if_tied: Option<Ledger>,
}

/// What a goal still needs once one result is final: "Clinched", "Magic
/// number 2", "Needs help" or "Out of reach".
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Ledger {
    pub value: String,
}

impl Move {
    /// Whether it counts toward a magic number, and not only toward strength
    /// of victory.
    pub fn counts(&self) -> bool {
        !matches!(self.decided_by.as_str(), "strength" | "proven")
    }
}

impl Clinch {
    /// Whether the goal named `key` is clinched.
    pub fn clinched(&self, key: &str) -> bool {
        self.goals
            .iter()
            .any(|goal| goal.goal == key && goal.state == "clinched")
    }

    /// Whether the team can no longer reach the goal named `key`, or `None`
    /// when the section doesn't say.
    pub fn out(&self, key: &str) -> Option<bool> {
        let entry = self.goals.iter().find(|goal| goal.goal == key)?;
        Some(entry.state == "out")
    }

    /// What is proven of game `id` when the rules take no side in it.
    pub fn no_side(&self, id: &str) -> Option<NoSide> {
        NoSide::of(id, &self.cannot_matter, &self.can_matter)
    }

    /// The side the rules alone say to root for in game `id`, if they do.
    pub fn side(&self, id: &str) -> Option<&Move> {
        self.moves
            .iter()
            .chain(&self.helps)
            .find(|side| side.id == id)
    }
}

/// The section.
#[component]
pub fn Certain(clinch: Clinch) -> Element {
    rsx! {
        div { class: "clinch",
            h3 { class: "ds-eyebrow clinch-head", "What's certain" }
            ul { class: "clinch-goals",
                for goal in clinch.goals {
                    li { key: "{goal.goal}", class: "clinch-goal", "data-state": "{goal.state}",
                        Row { goal: goal.clone() }
                    }
                }
            }
            if let Some(rule) = clinch.rule {
                details { class: "clinch-rule",
                    summary { "What the numbers mean" }
                    p {
                        "{rule}"
                        if let Some(url) = clinch.rule_url {
                            " "
                            a { href: "{url}", rel: "noopener", "What is a magic number?" }
                        }
                    }
                }
            }
        }
    }
}

/// One row: a line, with all its details behind one tap when it has any
/// (Jim, 2026-12-27: "one line then an accordion for ALL the details").
#[component]
fn Row(goal: GoalEntry) -> Element {
    let mut goal = goal;
    let short = goal
        .short
        .take()
        .unwrap_or_else(|| std::mem::take(&mut goal.lines).join(" "));
    let line = rsx! {
        span { class: "clinch-title", "{goal.title}" }
        " "
        span { class: "clinch-short", "{short}" }
        " "
        strong { class: "clinch-value",
            if let Some(number) = goal.number {
                span { aria_hidden: "true", "\u{1fa84} {number}" }
                span { class: "sr-only", "{goal.value}" }
            } else {
                "{goal.value}"
            }
        }
        if let Some(more) = &goal.more {
            " "
            span { class: "clinch-other", "{more}" }
        }
    };
    let opens = !goal.lines.is_empty()
        || !goal.every.is_empty()
        || goal.maybe.is_some()
        || !goal.ways.is_empty();
    if !opens {
        return rsx! {
            p { class: "clinch-line", {line} }
        };
    }
    rsx! {
        details { class: "clinch-more",
            summary { class: "clinch-line", {line} }
            for text in goal.lines {
                p { "{text}" }
            }
            if !goal.every.is_empty() {
                ul { class: "clinch-ways",
                    for way in goal.every {
                        li {
                            strong { "{way.title}" }
                            if let Some(why) = way.why {
                                " "
                                span { "{why}" }
                            }
                            Strength { teams: way.strength, of: "Strength of victory" }
                        }
                    }
                }
            }
            if let Some(maybe) = goal.maybe {
                p { "{maybe.title}:" }
                ul { class: "clinch-ways",
                    for (index , way) in maybe.ways.iter().enumerate() {
                        li {
                            strong { "{way}" }
                            Strength {
                                teams: maybe.strength.get(index).cloned().unwrap_or_default(),
                                of: "Strength of victory",
                            }
                            if let Some(level) = maybe.level.get(index).filter(|level| !level.is_empty()) {
                                span { class: "clinch-level", "{level}" }
                            }
                            Strength {
                                teams: maybe.strength_of_schedule.get(index).cloned().unwrap_or_default(),
                                of: "Strength of schedule",
                            }
                        }
                    }
                }
                if let Some(schedule) = maybe.schedule {
                    p { "{schedule}" }
                }
            }
            if !goal.ways.is_empty() {
                p { "{goal.ways_title}:" }
                ul { class: "clinch-ways",
                    for way in goal.ways {
                        li { "{way}" }
                    }
                }
            }
            if let Some(note) = goal.note {
                p { "{note}" }
            }
        }
    }
}

#[component]
fn Strength(teams: Vec<StrengthEntry>, of: &'static str) -> Element {
    if teams.is_empty() {
        return rsx! {};
    }
    rsx! {
        table { class: "clinch-strength",
            thead {
                tr {
                    th { "{of}" }
                    th { "Now" }
                    th { "Lowest" }
                    th { "Highest" }
                }
            }
            tbody {
                for entry in teams {
                    tr {
                        th { scope: "row", "{entry.team}" }
                        td { "{entry.now}" }
                        td { "{entry.low}" }
                        td { "{entry.high}" }
                    }
                }
            }
        }
    }
}
