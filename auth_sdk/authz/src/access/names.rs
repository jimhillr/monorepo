//! What an app's access tables keep to tell people apart, beside their
//! account IDs ([standards decision 0056](../../../../standards/docs/decisions/0056-account-ids-not-emails.md)).

use super::AccessError;

/// The longest label or name, in characters.
pub const MAX_NAME: usize = 80;

/// Which columns an app's access tables have.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Names {
    /// A request keeps a name and an email until it is answered. A person
    /// with a level has a label, and no email is kept.
    #[default]
    Labels,
    /// The first tables: the email is copied from the request and stays
    /// with the level, and there are no names or labels. Only Blue Eel's,
    /// until `sparkhill/issues/blue-eel-emails-1-add.md`.
    Emails,
}

impl Names {
    /// `typed` as a label or a name to keep: trimmed, and `None` when it is
    /// empty.
    ///
    /// # Errors
    ///
    /// [`AccessError::BadName`] for one that holds an `@` or a control
    /// character, is longer than [`MAX_NAME`], or has nowhere to go because
    /// the tables keep emails.
    pub(super) fn keep(self, typed: &str) -> Result<Option<String>, AccessError> {
        let name = typed.trim();
        if name.is_empty() {
            return Ok(None);
        }
        let fits = !name.contains(['@', '\u{ff20}', '\u{fe6b}'])
            && !name.chars().any(char::is_control)
            && name.chars().count() <= MAX_NAME;
        if self == Self::Labels && fits {
            Ok(Some(name.to_owned()))
        } else {
            Err(AccessError::BadName)
        }
    }
}
