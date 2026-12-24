//! What can go wrong changing flags.

use std::fmt;

use super::StoreError;

/// Why a change to flags was refused. A management Worker answers
/// [`FlagError::Forbidden`] with 403, a store error with 503, and the rest
/// with 400.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlagError {
    /// The caller may not do this: only an admin sets flags, and only for
    /// themselves may anyone turn a persona on.
    Forbidden,
    /// The app declares no such flag.
    UnknownFlag(String),
    /// The flag has no such choice.
    UnknownChoice { flag: String, choice: String },
    /// The flag can't be on for everyone yet, only for chosen people.
    PeopleOnly { flag: String, until: String },
    /// The app declares no such persona.
    UnknownPersona(String),
    /// A change needs a reason, for the history.
    NeedsWhy,
    /// An end date that has already passed.
    EndsInThePast,
    /// A `sub` that can't be a user ID.
    BadSubject(crate::Error),
    /// The store failed; nothing was changed.
    Store(StoreError),
}

impl fmt::Display for FlagError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Forbidden => write!(f, "you can't change this"),
            Self::UnknownFlag(flag) => write!(f, "`{flag}` isn't one of this app's flags"),
            Self::UnknownChoice { flag, choice } => {
                write!(f, "`{choice}` isn't one of the choices for `{flag}`")
            }
            Self::PeopleOnly { flag, until } => write!(
                f,
                "`{flag}` can't be on for everyone until {until}; you can turn it on for chosen people"
            ),
            Self::UnknownPersona(key) => write!(f, "`{key}` isn't one of this app's personas"),
            Self::NeedsWhy => write!(f, "say why, for the history"),
            Self::EndsInThePast => write!(f, "the end date has already passed"),
            Self::BadSubject(e) => write!(f, "{e}"),
            Self::Store(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for FlagError {}

impl From<StoreError> for FlagError {
    fn from(e: StoreError) -> Self {
        Self::Store(e)
    }
}
