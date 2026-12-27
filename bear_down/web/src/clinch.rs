//! What is certain for the guide's team, above any odds (BEAR-024, decision
//! 0024): what it has clinched and its magic numbers. The CLI works them out
//! from results and tiebreakers and writes the words
//! (`cli/src/clinch/entry.rs`); `cli/src/clinch/html.rs` draws the same
//! section before the app runs.

use dioxus::prelude::*;
use serde::Deserialize;

/// The guide's `clinch` section (`docs/rooting-json.md`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Clinch {
    pub goals: Vec<GoalEntry>,
    /// This week's games that have a side by the rules alone.
    #[serde(default)]
    pub moves: Vec<Move>,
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
    #[serde(default)]
    pub lines: Vec<String>,
    #[serde(default)]
    pub ways_title: String,
    #[serde(default)]
    pub ways: Vec<String>,
    /// Every way to clinch it, when there are two.
    #[serde(default)]
    pub choices: Vec<String>,
    /// Every way to clinch it, when there are more.
    #[serde(default)]
    pub paths: Vec<Path>,
    /// The ways that could come down to strength of victory.
    #[serde(default)]
    pub maybe: Option<Maybe>,
}

/// One way to clinch, behind its own tap.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Path {
    pub title: String,
    pub results: Vec<PathResult>,
    #[serde(default)]
    pub why: Option<String>,
}

/// One result a way takes, and when it is played.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct PathResult {
    pub text: String,
    pub when: String,
}

/// Results after which strength of victory could go either way.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Maybe {
    pub title: String,
    pub ways: Vec<String>,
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
    /// `strength` when it moves strength of victory only.
    #[serde(default)]
    pub decided_by: String,
}

impl Move {
    /// Whether it counts toward a magic number, and not only toward strength
    /// of victory.
    pub fn counts(&self) -> bool {
        self.decided_by != "strength"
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
                        p { class: "clinch-line",
                            span { class: "clinch-title", "{goal.title}" }
                            " "
                            strong { class: "clinch-value", "{goal.value}" }
                        }
                        for line in goal.lines {
                            p { class: "clinch-note", "{line}" }
                        }
                        if !goal.ways.is_empty() {
                            details { class: "clinch-ways",
                                summary { "{goal.ways_title}" }
                                ul {
                                    for way in goal.ways {
                                        li { "{way}" }
                                    }
                                }
                            }
                        }
                        EveryWay { choices: goal.choices, paths: goal.paths, maybe: goal.maybe }
                    }
                }
            }
            if let Some(rule) = clinch.rule {
                p { class: "clinch-rule",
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

/// Every way to clinch one goal: two are written out, more have a tap each.
#[component]
fn EveryWay(choices: Vec<String>, paths: Vec<Path>, maybe: Option<Maybe>) -> Element {
    rsx! {
        if !choices.is_empty() {
            ul { class: "clinch-choices",
                for choice in choices {
                    li { "{choice}" }
                }
            }
        }
        for path in paths {
            details { key: "{path.title}", class: "clinch-path",
                summary { "{path.title}" }
                ul {
                    for result in path.results {
                        li {
                            span { "{result.text}" }
                            " "
                            span { class: "clinch-when", "{result.when}" }
                        }
                    }
                }
                if let Some(why) = path.why {
                    p { class: "clinch-why", "{why}" }
                }
            }
        }
        if let Some(maybe) = maybe {
            details { class: "clinch-path clinch-maybe",
                summary { "{maybe.title}" }
                ul {
                    for way in maybe.ways {
                        li { "{way}" }
                    }
                }
            }
        }
    }
}
