//! Grant files: `<project>/authz/grants/<relation>/<handle>.sealed`
//! ([`auth_sdk` decision 0001](../../docs/decisions/0001-roles-in-the-repo-sealed-grants.md),
//! item 3). The folder is the role and is public; the file holds only the
//! person's subject, sealed (see `seal`, behind the `seal` feature). This
//! module needs no cryptography: it checks a grant's path and turns an
//! opened subject into the relationship it grants.

use crate::{Error, Object, Relationship, Schema};

/// The resource ID every grant is on. A grant file names only its
/// relation, so `grants/admin/owner-1.sealed` in Blue Eel's schema is
/// `blue_eel:main#admin@user:<subject>`.
pub const RESOURCE_ID: &str = "main";

/// The subject type grants are for.
pub const SUBJECT_TYPE: &str = "user";

/// The extension every grant file has.
pub const EXTENSION: &str = ".sealed";

/// The longest handle, `-` and number included.
const MAX_HANDLE_LEN: usize = 32;

/// Words a handle may start with besides its own relation's name: roles,
/// never names, so a handle can't identify anyone (decision 0001's
/// Downsides: "handles must not identify anyone, and the audit checks
/// their shape").
pub const HANDLE_WORDS: [&str; 14] = [
    "admin", "curator", "editor", "expert", "grant", "manager", "member", "operator", "owner",
    "person", "reviewer", "staff", "user", "viewer",
];

/// One grant file's place under `grants/`: the relation it grants and its
/// handle.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GrantPath {
    relation: String,
    handle: String,
}

impl GrantPath {
    /// Reads a path under a project's `authz/grants/` folder, such as
    /// `admin/owner-1.sealed`, and checks the handle's shape.
    ///
    /// # Errors
    ///
    /// [`Error::Grant`] when the path isn't `<relation>/<handle>.sealed`
    /// or the handle isn't `<word>-<number>` with a role word (see
    /// [`check_handle`]).
    pub fn parse(path: &str) -> Result<Self, Error> {
        let fail = |message: &str| Error::Grant {
            path: path.to_owned(),
            message: message.to_owned(),
        };
        let (relation, file) = path
            .split_once('/')
            .ok_or_else(|| fail("expected `<relation>/<handle>.sealed`"))?;
        let handle = file
            .strip_suffix(EXTENSION)
            .ok_or_else(|| fail("a grant file ends in `.sealed`"))?;
        if relation.is_empty() || handle.contains('/') {
            return Err(fail("expected `<relation>/<handle>.sealed`"));
        }
        check_handle(handle, relation).map_err(|message| fail(&message))?;
        Ok(Self {
            relation: relation.to_owned(),
            handle: handle.to_owned(),
        })
    }

    /// The relation (role) the grant gives, from its folder.
    #[must_use]
    pub fn relation(&self) -> &str {
        &self.relation
    }

    /// The handle, from its file name.
    #[must_use]
    pub fn handle(&self) -> &str {
        &self.handle
    }

    /// The relationship this grant gives `subject` (an opened grant's
    /// content, such as `auth0|abc`) under `schema`.
    ///
    /// # Errors
    ///
    /// [`Error::Grant`] when no type, or more than one, has this relation
    /// for users, and [`Error::BadReference`] when `subject` isn't a valid
    /// SpiceDB object ID.
    pub fn relationship(&self, schema: &Schema, subject: &str) -> Result<Relationship, Error> {
        let kind = self.resource_type(schema)?;
        Relationship::new(
            Object::new(kind, RESOURCE_ID)?,
            &self.relation,
            Object::new(SUBJECT_TYPE, subject)?,
        )
    }

    /// The one type in `schema` whose `relation` takes users.
    ///
    /// # Errors
    ///
    /// [`Error::Grant`] when none does, or several do.
    pub fn resource_type<'s>(&self, schema: &'s Schema) -> Result<&'s str, Error> {
        match schema.types_with_relation(&self.relation, SUBJECT_TYPE)[..] {
            [kind] => Ok(kind),
            [] => Err(self.fail(&format!(
                "no definition has a relation `{}` that takes `{SUBJECT_TYPE}`",
                self.relation
            ))),
            ref several => Err(self.fail(&format!(
                "`{}` is a relation on {}; a grant must name one type",
                self.relation,
                several.join(", ")
            ))),
        }
    }

    fn fail(&self, message: &str) -> Error {
        Error::Grant {
            path: self.to_string(),
            message: message.to_owned(),
        }
    }
}

impl std::fmt::Display for GrantPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/{}{EXTENSION}", self.relation, self.handle)
    }
}

/// Checks a handle's shape: `<word>-<number>`, such as `owner-1` or
/// `domain-expert-3`, at most 32 characters, where the word is one of
/// [`HANDLE_WORDS`] or the relation's own name (with `-` for `_`) and the
/// number has no leading zero. So a handle says which grant it is, never
/// whose.
///
/// # Errors
///
/// A message saying what is wrong.
pub fn check_handle(handle: &str, relation: &str) -> Result<(), String> {
    if handle.len() > MAX_HANDLE_LEN {
        return Err(format!(
            "the handle is longer than {MAX_HANDLE_LEN} characters"
        ));
    }
    let shape = "a handle is `<role word>-<number>`, such as `owner-1`";
    let (word, number) = handle.rsplit_once('-').ok_or_else(|| shape.to_owned())?;
    let number_ok = !number.is_empty()
        && number.len() <= 4
        && !number.starts_with('0')
        && number.bytes().all(|b| b.is_ascii_digit());
    let word_ok = !word.is_empty()
        && word
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase()));
    if !number_ok || !word_ok {
        return Err(shape.to_owned());
    }
    if HANDLE_WORDS.contains(&word) || word == relation.replace('_', "-") {
        Ok(())
    } else {
        Err(format!(
            "`{word}` isn't a role word; a handle starts with the relation's name or one of {}",
            HANDLE_WORDS.join(", ")
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLUE_EEL: &str = "definition user {}
        definition blue_eel {
          relation admin: user
          relation domain_expert: user
          permission tune = domain_expert + admin
        }
        definition program { relation owner: user }
        definition learner { relation owner: user }";

    #[test]
    fn good_handles() {
        for (handle, relation) in [
            ("owner-1", "admin"),
            ("curator-12", "manager"),
            ("domain-expert-3", "domain_expert"),
            ("admin-9999", "admin"),
        ] {
            assert_eq!(check_handle(handle, relation), Ok(()), "{handle}");
        }
    }

    #[test]
    fn handles_that_could_name_someone_are_refused() {
        for handle in [
            "jim-1",
            "jim",
            "owner",
            "owner-01",
            "owner-12345",
            "Owner-1",
            "owner_1",
            "owner--1",
            "-1",
            "owner-1a",
            "jim-hill-owner-1",
            "curator-curator-curator-curator-1",
        ] {
            assert!(check_handle(handle, "admin").is_err(), "{handle}");
        }
    }

    #[test]
    fn a_grant_path_gives_its_relationship() {
        let schema = Schema::parse(BLUE_EEL).unwrap();
        let grant = GrantPath::parse("admin/owner-1.sealed").unwrap();
        assert_eq!(grant.relation(), "admin");
        assert_eq!(grant.handle(), "owner-1");
        assert_eq!(grant.to_string(), "admin/owner-1.sealed");
        let relationship = grant.relationship(&schema, "auth0|abc").unwrap();
        assert_eq!(
            relationship.to_string(),
            "blue_eel:main#admin@user:auth0|abc"
        );
    }

    #[test]
    fn bad_grant_paths_are_refused() {
        for path in [
            "owner-1.sealed",
            "admin/owner-1.txt",
            "admin/x/owner-1.sealed",
            "/owner-1.sealed",
            "admin/jim-1.sealed",
        ] {
            assert!(
                matches!(GrantPath::parse(path), Err(Error::Grant { .. })),
                "{path}"
            );
        }
    }

    #[test]
    fn a_relation_must_be_on_exactly_one_type() {
        let schema = Schema::parse(BLUE_EEL).unwrap();
        let unknown = GrantPath::parse("editor/editor-1.sealed").unwrap();
        assert!(unknown.relationship(&schema, "auth0|abc").is_err());
        let ambiguous = GrantPath::parse("owner/owner-1.sealed").unwrap();
        let message = ambiguous
            .relationship(&schema, "auth0|abc")
            .unwrap_err()
            .to_string();
        assert!(message.contains("learner, program"), "{message}");
    }

    #[test]
    fn a_subject_must_be_a_valid_id() {
        let schema = Schema::parse(BLUE_EEL).unwrap();
        let grant = GrantPath::parse("admin/owner-1.sealed").unwrap();
        assert!(grant.relationship(&schema, "not an id").is_err());
    }
}
