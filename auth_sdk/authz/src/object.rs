//! Objects (`type:id`) and relationships (`type:id#relation@type:id`), in
//! SpiceDB's syntax and with its character rules, so a relationship written
//! here loads into SpiceDB unchanged.

use std::fmt;
use std::str::FromStr;

use crate::Error;

/// The longest object ID SpiceDB accepts.
const MAX_ID_LEN: usize = 1024;

/// One object: a type from the schema and an ID, such as `user:auth0|abc`
/// or `cookbook:main`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Object {
    kind: String,
    id: String,
}

impl Object {
    /// An object of type `kind` with ID `id`.
    ///
    /// # Errors
    ///
    /// [`Error::BadReference`] when the type isn't a SpiceDB type name or the
    /// ID holds characters SpiceDB doesn't allow (it allows letters, digits
    /// and `/ _ | - = +`).
    pub fn new(kind: &str, id: &str) -> Result<Self, Error> {
        let text = format!("{kind}:{id}");
        if !is_type_name(kind) {
            return Err(bad(&text, "the type must be a SpiceDB type name"));
        }
        if !is_object_id(id) {
            return Err(bad(
                &text,
                "the ID must be 1 to 1024 letters, digits or / _ | - = +",
            ));
        }
        Ok(Self {
            kind: kind.to_owned(),
            id: id.to_owned(),
        })
    }

    /// The object's type, such as `user`.
    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    /// The object's ID, such as `auth0|abc`.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl FromStr for Object {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let (kind, id) = text
            .split_once(':')
            .ok_or_else(|| bad(text, "expected `type:id`"))?;
        Self::new(kind, id)
    }
}

impl fmt::Display for Object {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.kind, self.id)
    }
}

/// One fact: `subject` holds `relation` on `resource`, written
/// `cookbook:main#manager@user:auth0|abc`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Relationship {
    resource: Object,
    relation: String,
    subject: Object,
}

impl Relationship {
    /// `subject` holds `relation` on `resource`.
    ///
    /// # Errors
    ///
    /// [`Error::BadReference`] when `relation` isn't a SpiceDB relation name.
    pub fn new(resource: Object, relation: &str, subject: Object) -> Result<Self, Error> {
        if !is_name(relation) {
            let text = format!("{resource}#{relation}@{subject}");
            return Err(bad(&text, "the relation must be a SpiceDB relation name"));
        }
        Ok(Self {
            resource,
            relation: relation.to_owned(),
            subject,
        })
    }

    /// Relationships one per line, as the `AUTHZ_RELATIONSHIPS` Worker
    /// secret holds them. Blank lines and lines starting with `//` are
    /// skipped.
    ///
    /// # Errors
    ///
    /// The first line that isn't a relationship.
    pub fn parse_lines(text: &str) -> Result<Vec<Self>, Error> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("//"))
            .map(str::parse)
            .collect()
    }

    /// The object the relation is on.
    #[must_use]
    pub fn resource(&self) -> &Object {
        &self.resource
    }

    /// The relation's name, such as `manager`.
    #[must_use]
    pub fn relation(&self) -> &str {
        &self.relation
    }

    /// Who holds it.
    #[must_use]
    pub fn subject(&self) -> &Object {
        &self.subject
    }
}

impl FromStr for Relationship {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self, Error> {
        let shape = "expected `type:id#relation@type:id`";
        let (resource, subject) = text.split_once('@').ok_or_else(|| bad(text, shape))?;
        let (resource, relation) = resource.split_once('#').ok_or_else(|| bad(text, shape))?;
        if subject.contains('#') {
            return Err(bad(
                text,
                "subject relations (`@type:id#relation`) aren't supported",
            ));
        }
        Self::new(resource.parse()?, relation, subject.parse()?)
    }
}

impl fmt::Display for Relationship {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}#{}@{}", self.resource, self.relation, self.subject)
    }
}

/// A definition, relation or permission name, as SpiceDB allows them: 3 to
/// 64 characters of `a-z`, `0-9` and `_`, starting with a letter and not
/// ending with `_`.
pub(crate) fn is_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    (3..=64).contains(&bytes.len())
        && bytes[0].is_ascii_lowercase()
        && bytes[bytes.len() - 1] != b'_'
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_')
}

/// A type name: a name, optionally after `prefix/` segments.
pub(crate) fn is_type_name(kind: &str) -> bool {
    kind.split('/').all(is_name)
}

pub(crate) fn is_object_id(id: &str) -> bool {
    (1..=MAX_ID_LEN).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"/_|-=+".contains(&b))
}

fn bad(text: &str, message: &str) -> Error {
    Error::BadReference {
        text: text.to_owned(),
        message: message.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_relationship_reads_and_writes_back_the_same() {
        let text = "cookbook:main#manager@user:auth0|abc-123";
        let relationship: Relationship = text.parse().unwrap();
        assert_eq!(relationship.resource().kind(), "cookbook");
        assert_eq!(relationship.resource().id(), "main");
        assert_eq!(relationship.relation(), "manager");
        assert_eq!(relationship.subject().id(), "auth0|abc-123");
        assert_eq!(relationship.to_string(), text);
    }

    #[test]
    fn prefixed_types_and_provider_subjects_are_allowed() {
        assert!("jimhillr/cookbook:main".parse::<Object>().is_ok());
        assert!("user:google-oauth2|1234567890".parse::<Object>().is_ok());
    }

    #[test]
    fn malformed_references_are_refused() {
        for text in [
            "user",
            "user:",
            "User:abc",
            "us:abc",
            "user_:abc",
            "user:a b",
            "user:a@b",
            "user:*",
        ] {
            assert!(text.parse::<Object>().is_err(), "{text}");
        }
        for text in [
            "cookbook:main@user:a",
            "cookbook:main#manager",
            "cookbook:main#Manager@user:a",
            "group:eng#member@user:a#x",
        ] {
            assert!(text.parse::<Relationship>().is_err(), "{text}");
        }
    }

    #[test]
    fn ids_longer_than_spicedb_allows_are_refused() {
        let long = "a".repeat(MAX_ID_LEN + 1);
        assert!(Object::new("user", &long).is_err());
        assert!(Object::new("user", &long[1..]).is_ok());
    }

    #[test]
    fn lines_skip_blanks_and_comments() {
        let text =
            "// the owner\ncookbook:main#manager@user:a\n\n  cookbook:main#editor@user:b  \n";
        let relationships = Relationship::parse_lines(text).unwrap();
        assert_eq!(relationships.len(), 2);
        assert_eq!(relationships[1].relation(), "editor");
    }
}
