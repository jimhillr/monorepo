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
    #[serde(default)]
    pub helps: Vec<Help>,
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
}

/// A game this week that counts toward a goal, by the rules alone.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Help {
    pub id: String,
    pub root_for: String,
    pub line: String,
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
    pub fn help(&self, id: &str) -> Option<&Help> {
        self.helps.iter().find(|help| help.id == id)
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
