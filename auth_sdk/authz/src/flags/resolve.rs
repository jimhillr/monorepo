//! [`Resolved`]: one person's flag choices, worked out from what the app
//! declares and what its store holds, failing closed to the code defaults
//! (decision 0007 item 2).

use std::collections::BTreeMap;

use super::decl::{Flags, Personas};
use super::{PERSONA_FLAG, Session, State, StateRow, UserSetting};

/// A persona someone has turned on for themselves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivePersona {
    pub key: String,
    /// For the banner, such as "New fan".
    pub name: String,
    /// The level it views as, if any: it only narrows.
    pub level: Option<String>,
    /// The sample-data set it runs on, if any.
    pub sample: Option<String>,
    /// When it ends by itself, in seconds since the Unix epoch.
    pub expires_at: u64,
}

/// One person's choice for every declared flag, and their persona.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Resolved {
    choices: BTreeMap<String, String>,
    defaults: BTreeMap<String, String>,
    persona: Option<ActivePersona>,
}

impl Resolved {
    /// Every flag at its code default, as on any failure.
    #[must_use]
    pub fn defaults(flags: &Flags) -> Self {
        let defaults: BTreeMap<String, String> = flags
            .flags()
            .iter()
            .map(|f| (f.key.clone(), f.default.clone()))
            .collect();
        Self {
            choices: defaults.clone(),
            defaults,
            persona: None,
        }
    }

    /// Works out the choices, highest first: a turned-on persona's
    /// choices, then the person's own setting, then the state for
    /// everyone, then the code default. `None` for either list means its
    /// read failed, which leaves that layer out. Rows naming a flag,
    /// choice, state or persona the app doesn't declare, and expired rows,
    /// count as no row. A `people_only` flag is never on for everyone,
    /// whatever its state says.
    #[must_use]
    pub fn resolve(
        flags: &Flags,
        personas: &Personas,
        states: Option<&[StateRow]>,
        mine: Option<&[UserSetting]>,
        now: u64,
    ) -> Self {
        let mut resolved = Self::defaults(flags);
        for row in states.unwrap_or_default() {
            let (Some(flag), Some(state)) = (flags.get(&row.flag), State::parse(&row.state)) else {
                continue;
            };
            let choice = match state {
                State::On if flag.people_only.is_none() => &flag.on,
                State::On | State::Off | State::Some => &flag.default,
            };
            resolved.choices.insert(flag.key.clone(), choice.clone());
        }
        let live = mine.unwrap_or_default().iter().filter(|s| s.live(now));
        let mut persona = None;
        for setting in live {
            if setting.flag == PERSONA_FLAG {
                persona = personas.get(&setting.choice).zip(setting.expires_at);
                continue;
            }
            if let Some(flag) = flags.get(&setting.flag)
                && flag.has(&setting.choice)
            {
                resolved
                    .choices
                    .insert(flag.key.clone(), setting.choice.clone());
            }
        }
        if let Some((p, expires_at)) = persona {
            for (key, choice) in &p.flags {
                if flags.get(key).is_some_and(|f| f.has(choice)) {
                    resolved.choices.insert(key.clone(), choice.clone());
                }
            }
            resolved.persona = Some(ActivePersona {
                key: p.key.clone(),
                name: p.name.clone(),
                level: p.level.clone(),
                sample: p.sample.clone(),
                expires_at,
            });
        }
        resolved
    }

    /// The choice for `flag`, or `None` for a flag the app doesn't declare.
    #[must_use]
    pub fn choice(&self, flag: &str) -> Option<&str> {
        self.choices.get(flag).map(String::as_str)
    }

    /// Whether `flag` is at anything but its default. An undeclared flag
    /// is never on.
    #[must_use]
    pub fn is_on(&self, flag: &str) -> bool {
        matches!(
            (self.choices.get(flag), self.defaults.get(flag)),
            (Some(choice), Some(default)) if choice != default
        )
    }

    /// Every flag and its choice, in key order.
    pub fn choices(&self) -> impl Iterator<Item = (&str, &str)> {
        self.choices.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }

    /// The persona they turned on, if any.
    #[must_use]
    pub fn persona(&self) -> Option<&ActivePersona> {
        self.persona.as_ref()
    }

    /// Whether this is a real session or a persona's, for the `sample`
    /// row rule.
    #[must_use]
    pub fn session(&self) -> Session {
        match &self.persona {
            None => Session::Real,
            Some(p) => Session::Persona {
                key: p.key.clone(),
                sample: p.sample.clone(),
            },
        }
    }
}
