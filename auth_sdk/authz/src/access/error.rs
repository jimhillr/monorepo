//! What can go wrong appointing someone or reading the store.

use std::fmt;

/// The store failed: D1 unreachable, a constraint, a trigger. It holds
/// the store's message, never a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "access store: {}", self.0)
    }
}

impl std::error::Error for StoreError {}

/// Why a change to someone's access was refused. A management Worker
/// answers [`AccessError::Forbidden`] with 403, a store error with 503,
/// and the rest with 400.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessError {
    /// The caller doesn't have `appoint`.
    Forbidden,
    /// The relation isn't one of the app's levels (and `admin` is one only when
    /// admins are in the app).
    UnknownLevel(String),
    /// They already have a level: change it instead.
    AlreadyAppointed,
    /// They have no level to change or remove.
    NotAppointed,
    /// The sealed admin's access comes from the repo and can't be changed
    /// here.
    IsAdmin,
    /// They are the only admin, and an app always has one (decision 0006
    /// item 3).
    LastAdmin,
    /// Making someone an admin needs their level or their own waiting
    /// request (decision 0006 item 2).
    NoRequest,
    /// A label or name that holds an `@` (so maybe an email), or is too
    /// long.
    BadName,
    /// A `sub` that can't be a user ID.
    BadSubject(crate::Error),
    /// The store failed; nothing was changed.
    Store(StoreError),
}

impl fmt::Display for AccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Forbidden => write!(f, "only the admin can change who has access"),
            Self::UnknownLevel(relation) => {
                write!(f, "`{relation}` isn't one of this app's levels")
            }
            Self::AlreadyAppointed => write!(f, "they already have a level; change it instead"),
            Self::NotAppointed => write!(f, "they have no level here"),
            Self::IsAdmin => write!(
                f,
                "the admin is set in the repo and can't be changed in the app"
            ),
            Self::LastAdmin => write!(
                f,
                "they're the only admin, and there always has to be one; make someone else an admin first"
            ),
            Self::NoRequest => write!(
                f,
                "only someone with a level, or whose own request is waiting, can be made an admin"
            ),
            Self::BadName => write!(
                f,
                "use a short name with no @, such as \"Ana, school therapist\"; emails aren't kept"
            ),
            Self::BadSubject(e) => write!(f, "{e}"),
            Self::Store(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AccessError {}

impl From<StoreError> for AccessError {
    fn from(e: StoreError) -> Self {
        Self::Store(e)
    }
}
