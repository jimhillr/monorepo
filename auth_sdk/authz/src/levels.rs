//! The access levels an app's admin can give people, from its public
//! `authz/levels.toml` ([decision 0002](../../docs/decisions/0002-one-admin-appoints-access-levels.md)
//! item 3):
//!
//! ```toml
//! [[level]]
//! relation = "domain_expert"
//! name = "Domain expert"
//! description = "Reviews the lettering and leaves feedback on each letter."
//! ```
//!
//! Both rules are checked here, when an app loads its files, and by
//! `chores authz check` in the audit:
//!
//! - AUZ-006 ([`main_type`]): exactly one type has `relation admin: user`
//!   and `permission appoint = admin`, and no other type has an `admin`.
//! - AUZ-007 ([`Levels::parse`]): every level is a relation on that type
//!   that takes only `user`, named once, and `admin` is never a level.

use serde::Deserialize;

use crate::Error;
use crate::grants::SUBJECT_TYPE;
use crate::schema::{Member, Schema};

/// The relation every app's admin holds: a row in the app's own store
/// (decision 0006), or a sealed grant until the app moves.
pub const ADMIN: &str = "admin";

/// The permission that lets someone appoint, change and remove levels.
pub const APPOINT: &str = "appoint";

/// The level every app has beside the admin, added by the library and
/// never written in `levels.toml` ([decision 0007](../../docs/decisions/0007-per-user-flags-and-personas.md)
/// item 5): a tester may turn personas on for their own account and
/// nothing else. It gives no relation in the schema, so it passes no
/// permission check.
pub const TESTER: &str = "tester";

/// What the People and access page says about [`ADMIN`] in an app whose
/// admins are in the app. The library adds it; it is never in
/// `levels.toml` (AUZ-007).
#[must_use]
pub fn admin() -> Level {
    Level {
        relation: ADMIN.to_owned(),
        name: "Admin".to_owned(),
        description:
            "Everything in this app, and giving and taking access, other admins' included."
                .to_owned(),
    }
}

/// What the People and access page says about [`TESTER`].
#[must_use]
pub fn tester() -> Level {
    Level {
        relation: TESTER.to_owned(),
        name: "Tester".to_owned(),
        description: "Can turn a persona on for their own account, to see the app as someone else would. Gives no other access.".to_owned(),
    }
}

/// One level a person can be given, in plain words for the management
/// app's People and access page.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    /// The schema relation it gives, such as `domain_expert`.
    pub relation: String,
    /// What the page calls it, such as "Domain expert".
    pub name: String,
    /// One sentence on what it lets someone do.
    pub description: String,
}

/// An app's levels, checked against its schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Levels {
    resource_type: String,
    levels: Vec<Level>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    level: Vec<Level>,
}

impl Levels {
    /// Reads `levels.toml` and checks it against `schema` (AUZ-006 first,
    /// then AUZ-007).
    ///
    /// # Errors
    ///
    /// [`Error::Levels`] naming the rule that failed.
    pub fn parse(text: &str, schema: &Schema) -> Result<Self, Error> {
        let resource_type = main_type(schema)?.to_owned();
        let file: File = toml::from_str(text).map_err(|e| {
            fail(
                "AUZ-007",
                &format!("levels.toml doesn't parse: {}", e.message()),
            )
        })?;
        let Some(definition) = schema.definition(&resource_type) else {
            return Err(fail("AUZ-006", "the main type went missing"));
        };
        for (i, level) in file.level.iter().enumerate() {
            let relation = level.relation.as_str();
            if relation == ADMIN {
                return Err(fail(
                    "AUZ-007",
                    "`admin` is never in levels.toml: every app has it, from the library",
                ));
            }
            if relation == TESTER {
                return Err(fail(
                    "AUZ-007",
                    "`tester` is never in levels.toml: every app has it, from the library",
                ));
            }
            match definition.members.get(relation) {
                Some(Member::Relation(types)) if types == &[SUBJECT_TYPE] => {}
                Some(Member::Relation(_)) => {
                    return Err(fail(
                        "AUZ-007",
                        &format!("`{resource_type}#{relation}` must take only `{SUBJECT_TYPE}`"),
                    ));
                }
                _ => {
                    return Err(fail(
                        "AUZ-007",
                        &format!("`{resource_type}` has no relation `{relation}`"),
                    ));
                }
            }
            if file.level[..i].iter().any(|l| l.relation == relation) {
                return Err(fail(
                    "AUZ-007",
                    &format!("level `{relation}` is named twice"),
                ));
            }
            if level.name.trim().is_empty() || level.description.trim().is_empty() {
                return Err(fail(
                    "AUZ-007",
                    &format!("level `{relation}` needs a name and a description"),
                ));
            }
        }
        Ok(Self {
            resource_type,
            levels: file.level,
        })
    }

    /// The app's main type, the one with the admin.
    #[must_use]
    pub fn resource_type(&self) -> &str {
        &self.resource_type
    }

    /// Every level, in the file's order.
    #[must_use]
    pub fn levels(&self) -> &[Level] {
        &self.levels
    }

    /// Every level the admin can give: the file's, then [`TESTER`].
    #[must_use]
    pub fn appointable(&self) -> Vec<Level> {
        let mut all = self.levels.clone();
        all.push(tester());
        all
    }

    /// Whether the admin can give `relation`: a level in the file, or
    /// [`TESTER`].
    #[must_use]
    pub fn can_give(&self, relation: &str) -> bool {
        relation == TESTER || self.get(relation).is_some()
    }

    /// The level that gives `relation`, if it is one.
    #[must_use]
    pub fn get(&self, relation: &str) -> Option<&Level> {
        self.levels.iter().find(|l| l.relation == relation)
    }
}

/// The type that holds the admin (AUZ-006): exactly one type has
/// `relation admin: user` and `permission appoint = admin`, and no other
/// type has a member named `admin`.
///
/// # Errors
///
/// [`Error::Levels`] with AUZ-006.
pub fn main_type(schema: &Schema) -> Result<&str, Error> {
    let with_admin: Vec<&str> = schema
        .kinds()
        .filter(|kind| {
            schema
                .definition(kind)
                .is_some_and(|d| d.members.contains_key(ADMIN))
        })
        .collect();
    let kind = match with_admin[..] {
        [kind] => kind,
        [] => {
            return Err(fail(
                "AUZ-006",
                "no type has `relation admin: user`; the app's main type needs one",
            ));
        }
        ref several => {
            return Err(fail(
                "AUZ-006",
                &format!(
                    "only the main type has an `admin`, but {} do",
                    several.join(", ")
                ),
            ));
        }
    };
    let Some(definition) = schema.definition(kind) else {
        return Err(fail("AUZ-006", "the main type went missing"));
    };
    if !matches!(definition.members.get(ADMIN), Some(Member::Relation(t)) if t == &[SUBJECT_TYPE]) {
        return Err(fail(
            "AUZ-006",
            &format!("`{kind}#admin` must be `relation admin: {SUBJECT_TYPE}`"),
        ));
    }
    if !matches!(definition.members.get(APPOINT), Some(Member::Permission(u)) if u == &[ADMIN]) {
        return Err(fail(
            "AUZ-006",
            &format!("`{kind}` needs `permission appoint = admin`, and nothing more"),
        ));
    }
    Ok(kind)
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

    const SCHEMA: &str = "definition user {}
        definition blue_eel {
          relation admin: user
          relation domain_expert: user
          permission appoint = admin
          permission tune = domain_expert + admin
        }
        definition program {
          relation owner: user
          permission edit = owner
        }";

    const LEVELS: &str = r#"
        [[level]]
        relation = "domain_expert"
        name = "Domain expert"
        description = "Reviews the lettering."
    "#;

    fn rule(result: Result<Levels, Error>) -> String {
        match result {
            Err(Error::Levels { rule, .. }) => rule,
            other => panic!("expected a levels error, got {other:?}"),
        }
    }

    #[test]
    fn reads_the_levels() {
        let schema = Schema::parse(SCHEMA).unwrap();
        let levels = Levels::parse(LEVELS, &schema).unwrap();
        assert_eq!(levels.resource_type(), "blue_eel");
        assert_eq!(levels.levels().len(), 1);
        assert_eq!(levels.get("domain_expert").unwrap().name, "Domain expert");
        assert!(levels.get("admin").is_none());
        assert!(
            levels.get(TESTER).is_none(),
            "the tester isn't a file level"
        );
        assert!(levels.can_give(TESTER) && levels.can_give("domain_expert"));
        assert!(!levels.can_give("admin"));
        let names: Vec<String> = levels.appointable().into_iter().map(|l| l.name).collect();
        assert_eq!(names, ["Domain expert", "Tester"]);
    }

    #[test]
    fn the_main_type_needs_admin_and_appoint() {
        for schema in [
            "definition user {} definition app { relation curator: user permission manage = curator }",
            "definition user {} definition app { relation admin: user permission manage = admin }",
            "definition user {} definition app { relation admin: user relation curator: user \
             permission appoint = admin + curator }",
            "definition user {} definition group {} definition app { relation admin: user | group \
             permission appoint = admin }",
            "definition user {} definition app { relation admin: user permission appoint = admin } \
             definition other { relation admin: user permission extra = admin }",
        ] {
            let schema = Schema::parse(schema).unwrap();
            assert_eq!(
                rule(Levels::parse(LEVELS, &schema)),
                "AUZ-006",
                "{schema:?}"
            );
        }
    }

    #[test]
    fn every_level_is_a_user_relation_on_the_main_type() {
        let schema = Schema::parse(SCHEMA).unwrap();
        // An app may have no level of its own: it still has the tester.
        let none = Levels::parse("# none yet", &schema).unwrap();
        assert!(none.levels().is_empty() && none.can_give(TESTER));
        for levels in [
            "[[levels]]",
            "[[level]]\nrelation = \"admin\"\nname = \"Admin\"\ndescription = \"All of it.\"",
            "[[level]]\nrelation = \"tester\"\nname = \"Tester\"\ndescription = \"Ours.\"",
            "[[level]]\nrelation = \"tune\"\nname = \"Tuner\"\ndescription = \"A permission.\"",
            "[[level]]\nrelation = \"owner\"\nname = \"Owner\"\ndescription = \"Another type.\"",
            "[[level]]\nrelation = \"domain_expert\"\nname = \"\"\ndescription = \"No name.\"",
            "[[level]]\nrelation = \"domain_expert\"\nname = \"A\"\ndescription = \"B\"\ncolor = 1",
            &format!("{LEVELS}\n{LEVELS}"),
        ] {
            assert_eq!(rule(Levels::parse(levels, &schema)), "AUZ-007", "{levels}");
        }
    }
}
