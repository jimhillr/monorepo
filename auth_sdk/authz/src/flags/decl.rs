//! What an app declares in code, next to its `levels.toml`
//! ([decision 0007](../../docs/decisions/0007-per-user-flags-and-personas.md)
//! item 4): its flags in `authz/flags.toml` and its personas in
//! `authz/personas.toml`.
//!
//! ```toml
//! # flags.toml
//! [[flag]]
//! key = "sponsor"
//! description = "The sponsor buttons on the home page."
//! # choices = ["off", "on"]   the default
//! # default = "off"           the default
//! # on = "on"                 what "on for everyone" gives; the first choice that isn't the default
//! # people_only = "sponsorship is live"   until then, on only for chosen people, never for everyone
//! ```
//!
//! ```toml
//! # personas.toml
//! [[sample]]
//! key = "sample_family"
//! description = "A guardian with two learners and no real progress."
//!
//! [[persona]]
//! key = "new_fan"
//! name = "New fan"
//! description = "Someone who hasn't picked a team yet."
//! flags = { sponsor = "on" }
//! level = "domain_expert"   # optional: view as this level (narrows only)
//! sample = "sample_family"  # optional: the sample data it runs on
//! ```
//!
//! The rules are checked here, when an app loads its files, and by
//! `chores personas` in the audit:
//!
//! | Code | What fails |
//! | --- | --- |
//! | PER-001 | `flags.toml`: a key that isn't a plain identifier or is used twice, no description, fewer than two choices, a choice that isn't a plain identifier or is used twice, or a `default` or `on` that isn't one of the choices (or `on` equal to `default`), or an empty `people_only` |
//! | PER-002 | `personas.toml`: a persona or sample key that isn't a plain identifier or is used twice, or a persona without a name or description |
//! | PER-003 | A persona sets a flag `flags.toml` doesn't declare, or a choice that flag doesn't have |
//! | PER-004 | A persona views as a level `levels.toml` doesn't have (`admin` never is one) |
//! | PER-005 | A persona names a sample set `personas.toml` doesn't declare |

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Error;
use crate::levels::Levels;

/// The longest key or choice: they go into SQL values and JSON as they
/// are, so they stay short and plain.
pub const MAX_KEY: usize = 40;

/// One switch an app declares, with its plain-language choices.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flag {
    /// Such as `sponsor`.
    pub key: String,
    /// One sentence on what it changes, for the Flags page.
    pub description: String,
    /// At least two, such as `off` and `on`.
    pub choices: Vec<String>,
    /// What everyone gets with no state set, and on any failure.
    pub default: String,
    /// What everyone gets when the state is `on`.
    pub on: String,
    /// What must happen before it can be on for everyone, such as
    /// "sponsorship is live". Until the app's code drops this line, only
    /// chosen people can have it on, to preview it. `None` for most flags.
    pub people_only: Option<String>,
}

impl Flag {
    /// Whether `choice` is one of this flag's choices.
    #[must_use]
    pub fn has(&self, choice: &str) -> bool {
        self.choices.iter().any(|c| c == choice)
    }
}

/// An app's flags, from `flags.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Flags {
    flags: Vec<Flag>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlagsFile {
    #[serde(default)]
    flag: Vec<FlagEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FlagEntry {
    key: String,
    description: String,
    choices: Option<Vec<String>>,
    default: Option<String>,
    on: Option<String>,
    people_only: Option<String>,
}

impl Flags {
    /// Reads `flags.toml` (PER-001). An empty file is an app with no
    /// flags, which is fine: it then makes no flag calls at all.
    ///
    /// # Errors
    ///
    /// [`Error::Levels`] with PER-001.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let file: FlagsFile = toml::from_str(text).map_err(|e| {
            fail(
                "PER-001",
                &format!("flags.toml doesn't parse: {}", e.message()),
            )
        })?;
        let mut flags: Vec<Flag> = Vec::with_capacity(file.flag.len());
        for entry in file.flag {
            let key = entry.key;
            plain("PER-001", "flag key", &key)?;
            if flags.iter().any(|f| f.key == key) {
                return Err(fail("PER-001", &format!("flag `{key}` is declared twice")));
            }
            if entry.description.trim().is_empty() {
                return Err(fail(
                    "PER-001",
                    &format!("flag `{key}` needs a description"),
                ));
            }
            let choices = entry
                .choices
                .unwrap_or_else(|| vec!["off".to_owned(), "on".to_owned()]);
            if choices.len() < 2 {
                return Err(fail(
                    "PER-001",
                    &format!("flag `{key}` needs at least two choices"),
                ));
            }
            for (i, choice) in choices.iter().enumerate() {
                plain("PER-001", &format!("flag `{key}` choice"), choice)?;
                if choices[..i].contains(choice) {
                    return Err(fail(
                        "PER-001",
                        &format!("flag `{key}` has the choice `{choice}` twice"),
                    ));
                }
            }
            let default = entry.default.unwrap_or_else(|| choices[0].clone());
            if !choices.contains(&default) {
                return Err(fail(
                    "PER-001",
                    &format!("flag `{key}`'s default `{default}` isn't one of its choices"),
                ));
            }
            let on = match entry.on {
                Some(on) => on,
                None => choices
                    .iter()
                    .find(|c| **c != default)
                    .cloned()
                    .unwrap_or_default(),
            };
            if !choices.contains(&on) || on == default {
                return Err(fail(
                    "PER-001",
                    &format!("flag `{key}`'s `on` must be one of its choices and not the default"),
                ));
            }
            if entry
                .people_only
                .as_ref()
                .is_some_and(|until| until.trim().is_empty())
            {
                return Err(fail(
                    "PER-001",
                    &format!("flag `{key}`'s `people_only` must say what it waits for"),
                ));
            }
            flags.push(Flag {
                key,
                description: entry.description,
                choices,
                default,
                on,
                people_only: entry.people_only,
            });
        }
        Ok(Self { flags })
    }

    /// Every flag, in the file's order.
    #[must_use]
    pub fn flags(&self) -> &[Flag] {
        &self.flags
    }

    /// The flag `key`, if declared.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Flag> {
        self.flags.iter().find(|f| f.key == key)
    }

    /// Whether the app declares no flags: then it needs no flag calls.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.flags.is_empty()
    }
}

/// A named sample-data set the app's code knows how to load.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sample {
    pub key: String,
    pub description: String,
}

/// A named kind of user, to view the app as.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Persona {
    /// Such as `new_fan`.
    pub key: String,
    /// What the switcher and banner call it, such as "New fan".
    pub name: String,
    /// One sentence on who this is.
    pub description: String,
    /// The flag choices it turns on, by flag key.
    #[serde(default)]
    pub flags: BTreeMap<String, String>,
    /// A level to view as: it only ever narrows what the account may do.
    pub level: Option<String>,
    /// The sample-data set it runs on, for a role the account doesn't hold.
    pub sample: Option<String>,
}

/// An app's personas and sample sets, from `personas.toml`, checked
/// against its flags and levels.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Personas {
    samples: Vec<Sample>,
    personas: Vec<Persona>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PersonasFile {
    #[serde(default)]
    sample: Vec<Sample>,
    #[serde(default)]
    persona: Vec<Persona>,
}

impl Personas {
    /// Reads `personas.toml` and checks it against the app's flags and
    /// levels (PER-002 to PER-005). An app without levels passes `None`,
    /// and then no persona may name one.
    ///
    /// # Errors
    ///
    /// [`Error::Levels`] naming the rule that failed.
    pub fn parse(text: &str, flags: &Flags, levels: Option<&Levels>) -> Result<Self, Error> {
        let file: PersonasFile = toml::from_str(text).map_err(|e| {
            fail(
                "PER-002",
                &format!("personas.toml doesn't parse: {}", e.message()),
            )
        })?;
        for (i, sample) in file.sample.iter().enumerate() {
            plain("PER-002", "sample key", &sample.key)?;
            if file.sample[..i].iter().any(|s| s.key == sample.key) {
                return Err(fail(
                    "PER-002",
                    &format!("sample `{}` is declared twice", sample.key),
                ));
            }
        }
        for (i, persona) in file.persona.iter().enumerate() {
            let key = &persona.key;
            plain("PER-002", "persona key", key)?;
            if file.persona[..i].iter().any(|p| &p.key == key) {
                return Err(fail(
                    "PER-002",
                    &format!("persona `{key}` is declared twice"),
                ));
            }
            if persona.name.trim().is_empty() || persona.description.trim().is_empty() {
                return Err(fail(
                    "PER-002",
                    &format!("persona `{key}` needs a name and a description"),
                ));
            }
            for (flag, choice) in &persona.flags {
                match flags.get(flag) {
                    Some(f) if f.has(choice) => {}
                    Some(_) => {
                        return Err(fail(
                            "PER-003",
                            &format!(
                                "persona `{key}` sets `{flag}` to `{choice}`, which isn't one of its choices"
                            ),
                        ));
                    }
                    None => {
                        return Err(fail(
                            "PER-003",
                            &format!(
                                "persona `{key}` sets `{flag}`, which flags.toml doesn't declare"
                            ),
                        ));
                    }
                }
            }
            if let Some(level) = &persona.level
                && levels.and_then(|l| l.get(level)).is_none()
            {
                return Err(fail(
                    "PER-004",
                    &format!(
                        "persona `{key}` views as `{level}`, which isn't one of the app's levels"
                    ),
                ));
            }
            if let Some(sample) = &persona.sample
                && !file.sample.iter().any(|s| &s.key == sample)
            {
                return Err(fail(
                    "PER-005",
                    &format!(
                        "persona `{key}` runs on sample `{sample}`, which personas.toml doesn't declare"
                    ),
                ));
            }
        }
        Ok(Self {
            samples: file.sample,
            personas: file.persona,
        })
    }

    /// Every persona, in the file's order.
    #[must_use]
    pub fn personas(&self) -> &[Persona] {
        &self.personas
    }

    /// Every sample set, in the file's order.
    #[must_use]
    pub fn samples(&self) -> &[Sample] {
        &self.samples
    }

    /// The persona `key`, if declared.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Persona> {
        self.personas.iter().find(|p| p.key == key)
    }
}

/// Whether `text` is a plain identifier: lowercase letters, digits and
/// `_`, starting with a letter, at most [`MAX_KEY`] long.
#[must_use]
pub fn is_plain(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && text.len() <= MAX_KEY
}

fn plain(rule: &str, what: &str, text: &str) -> Result<(), Error> {
    if is_plain(text) {
        Ok(())
    } else {
        Err(fail(
            rule,
            &format!(
                "{what} `{text}` must be lowercase letters, digits and `_`, starting with a letter, at most {MAX_KEY} long"
            ),
        ))
    }
}

fn fail(rule: &str, message: &str) -> Error {
    Error::Levels {
        rule: rule.to_owned(),
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Schema;

    const FLAGS: &str = r#"
        [[flag]]
        key = "sponsor"
        description = "The sponsor buttons."

        [[flag]]
        key = "theme"
        description = "The colors."
        choices = ["classic", "earthy", "bright"]
        default = "classic"
        on = "earthy"
    "#;

    const PERSONAS: &str = r#"
        [[sample]]
        key = "sample_family"
        description = "A sample guardian and two learners."

        [[persona]]
        key = "guardian"
        name = "Guardian"
        description = "A parent setting up practice."
        flags = { sponsor = "on", theme = "bright" }
        level = "reviewer"
        sample = "sample_family"

        [[persona]]
        key = "new_fan"
        name = "New fan"
        description = "Nothing picked yet."
    "#;

    fn levels() -> Levels {
        let schema = Schema::parse(
            "definition user {}
             definition app {
               relation admin: user
               relation reviewer: user
               permission appoint = admin
             }",
        )
        .unwrap();
        Levels::parse(
            "[[level]]\nrelation = \"reviewer\"\nname = \"Reviewer\"\ndescription = \"Reads.\"",
            &schema,
        )
        .unwrap()
    }

    fn rule<T: std::fmt::Debug>(result: Result<T, Error>) -> String {
        match result {
            Err(Error::Levels { rule, .. }) => rule,
            other => panic!("expected a rule, got {other:?}"),
        }
    }

    #[test]
    fn reads_flags_with_their_defaults() {
        let flags = Flags::parse(FLAGS).unwrap();
        let sponsor = flags.get("sponsor").unwrap();
        assert_eq!(sponsor.choices, ["off", "on"]);
        assert_eq!(
            (sponsor.default.as_str(), sponsor.on.as_str()),
            ("off", "on")
        );
        let theme = flags.get("theme").unwrap();
        assert_eq!(
            (theme.default.as_str(), theme.on.as_str()),
            ("classic", "earthy")
        );
        assert!(Flags::parse("").unwrap().is_empty());
    }

    #[test]
    fn per_001_bad_flags() {
        for text in [
            "[[flag]]\nkey = \"Sponsor\"\ndescription = \"x\"",
            "[[flag]]\nkey = \"a\"\ndescription = \"\"",
            "[[flag]]\nkey = \"a\"\ndescription = \"x\"\nchoices = [\"only\"]",
            "[[flag]]\nkey = \"a\"\ndescription = \"x\"\nchoices = [\"x\", \"x\"]",
            "[[flag]]\nkey = \"a\"\ndescription = \"x\"\nchoices = [\"x\", \"Y\"]",
            "[[flag]]\nkey = \"a\"\ndescription = \"x\"\ndefault = \"maybe\"",
            "[[flag]]\nkey = \"a\"\ndescription = \"x\"\non = \"off\"",
            "[[flag]]\nkey = \"a\"\ndescription = \"x\"\ncolor = 1",
            "[[flag]]\nkey = \"a\"\ndescription = \"x\"\n[[flag]]\nkey = \"a\"\ndescription = \"y\"",
        ] {
            assert_eq!(rule(Flags::parse(text)), "PER-001", "{text}");
        }
    }

    #[test]
    fn reads_personas() {
        let flags = Flags::parse(FLAGS).unwrap();
        let personas = Personas::parse(PERSONAS, &flags, Some(&levels())).unwrap();
        let guardian = personas.get("guardian").unwrap();
        assert_eq!(guardian.flags["theme"], "bright");
        assert_eq!(guardian.level.as_deref(), Some("reviewer"));
        assert_eq!(personas.personas().len(), 2);
        assert_eq!(personas.samples()[0].key, "sample_family");
    }

    #[test]
    fn persona_rules() {
        let flags = Flags::parse(FLAGS).unwrap();
        let levels = levels();
        let persona = |extra: &str| {
            format!("[[persona]]\nkey = \"p\"\nname = \"P\"\ndescription = \"d\"\n{extra}")
        };
        for (text, code) in [
            ("[[persona]]\nkey = \"P\"\nname = \"P\"\ndescription = \"d\"".to_owned(), "PER-002"),
            ("[[persona]]\nkey = \"p\"\nname = \"\"\ndescription = \"d\"".to_owned(), "PER-002"),
            (format!("{}\n{}", persona(""), persona("")), "PER-002"),
            ("[[sample]]\nkey = \"s\"\ndescription = \"d\"\n[[sample]]\nkey = \"s\"\ndescription = \"d\"".to_owned(), "PER-002"),
            (persona("flags = { colors = \"on\" }"), "PER-003"),
            (persona("flags = { sponsor = \"maybe\" }"), "PER-003"),
            (persona("level = \"admin\""), "PER-004"),
            (persona("level = \"curator\""), "PER-004"),
            (persona("sample = \"nobody\""), "PER-005"),
        ] {
            assert_eq!(
                rule(Personas::parse(&text, &flags, Some(&levels))),
                code,
                "{text}"
            );
        }
        assert_eq!(
            rule(Personas::parse(
                &persona("level = \"reviewer\""),
                &flags,
                None
            )),
            "PER-004",
            "no levels file, no level"
        );
    }
}
