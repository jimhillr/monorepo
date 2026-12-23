//! The questions Blue Eel asks its experts, compiled in from
//! `sparkhill/docs/expert-questions.toml`: a new question is a reviewed
//! change, and nobody types questions into the live app. The tests hold
//! every question to the file's rules.

use std::collections::BTreeMap;

use serde::Deserialize;
use sparkhill_tracing::modes::declared;

use super::wire::{About, LabChoice};

/// The file, as the build reads it.
pub const FILE: &str = include_str!("../../../docs/expert-questions.toml");

/// The most choices a question offers.
pub const MAX_CHOICES: usize = 5;

/// The longest choice, in characters.
pub const MAX_CHOICE: usize = 40;

/// One `[[question]]` in the file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asked {
    pub id: String,
    pub asked: String,
    pub about: About,
    pub words: String,
    #[serde(default)]
    pub choices: Vec<String>,
    #[serde(default)]
    pub lab: BTreeMap<String, String>,
    #[serde(default)]
    pub version: Option<String>,
    /// The to-do the answers unblock; never sent to the app.
    pub todo: String,
}

impl Asked {
    /// The Practice lab choices, in the lab's own order.
    #[must_use]
    pub fn lab(&self) -> Vec<LabChoice> {
        sparkhill_tracing::modes::DECLARED
            .iter()
            .filter_map(|mode| {
                self.lab.get(mode.key).map(|choice| LabChoice {
                    mode: mode.key.to_owned(),
                    choice: choice.clone(),
                })
            })
            .collect()
    }

    /// Whether `choice` is one this question offers.
    #[must_use]
    pub fn offers(&self, choice: &str) -> bool {
        self.choices.iter().any(|c| c == choice)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    question: Vec<Asked>,
}

/// Every question in the file, in its order.
///
/// # Errors
///
/// The file can't be read as questions, or one breaks a rule
/// ([`check`]): a sentence naming the question.
pub fn questions() -> Result<Vec<Asked>, String> {
    read(FILE)
}

/// The questions in `text`, checked.
///
/// # Errors
///
/// As [`questions`].
pub fn read(text: &str) -> Result<Vec<Asked>, String> {
    let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut seen = Vec::new();
    for asked in &file.question {
        check(asked).map_err(|why| format!("question {}: {why}", asked.id))?;
        if seen.contains(&asked.id.as_str()) {
            return Err(format!("question {} is in the file twice", asked.id));
        }
        seen.push(asked.id.as_str());
    }
    Ok(file.question)
}

/// One question's rules.
fn check(asked: &Asked) -> Result<(), &'static str> {
    let kebab = |s: &str| {
        !s.is_empty()
            && s.len() <= 60
            && !s.starts_with('-')
            && !s.ends_with('-')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    };
    if !kebab(&asked.id) {
        return Err("its id must be kebab-case, at most 60 characters");
    }
    let day = asked.asked.as_bytes();
    if day.len() != 10
        || day[4] != b'-'
        || day[7] != b'-'
        || !day
            .iter()
            .enumerate()
            .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit())
    {
        return Err("asked must be a day, YYYY-MM-DD");
    }
    if asked.words.trim().is_empty() || asked.words.chars().count() > 600 {
        return Err("its words must be there, at most 600 characters");
    }
    if asked.choices.len() > MAX_CHOICES {
        return Err("it offers at most 5 choices");
    }
    for (i, choice) in asked.choices.iter().enumerate() {
        if choice.trim().is_empty() || choice.chars().count() > MAX_CHOICE {
            return Err("each choice is a few words, at most 40 characters");
        }
        if asked.choices[..i].contains(choice) {
            return Err("each choice is offered once");
        }
    }
    for (mode, choice) in &asked.lab {
        let Some(declared) = declared(mode) else {
            return Err("its lab names a mode Blue Eel doesn't declare");
        };
        if !declared.choices.iter().any(|(key, _)| key == choice) {
            return Err("its lab picks a choice the mode doesn't have");
        }
    }
    match asked.about {
        About::Practice | About::Look => {
            if asked.lab.is_empty() || asked.version.is_some() {
                return Err("a practice or look question sets up the lab, not a version");
            }
        }
        About::Letters => {
            let known = asked.version.as_deref().is_some_and(|v| {
                sparkhill_tracing::letters::LetterSet::ALL
                    .iter()
                    .any(|set| set.as_str() == v)
            });
            if !known || !asked.lab.is_empty() {
                return Err("a letters question opens a lettering version Blue Eel has");
            }
        }
    }
    let todo = &asked.todo;
    let markdown = std::path::Path::new(todo)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md"));
    if !markdown || todo.starts_with('/') || todo.contains("..") {
        return Err("its todo is a to-do file's path from the repo root");
    }
    Ok(())
}
