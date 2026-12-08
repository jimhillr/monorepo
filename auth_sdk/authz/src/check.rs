//! Answers "may this subject do this to that?" from a schema and a set of
//! relationships, both already checked against each other.

use std::collections::HashSet;

use crate::schema::{Member, Schema};
use crate::{Error, Object, Relationship};

/// A schema and the relationships that hold, ready to answer
/// [`Authorizer::check`]. It holds only what it is given, so a Worker
/// without its relationships grants nothing.
#[derive(Debug, Clone)]
pub struct Authorizer {
    schema: Schema,
    relationships: HashSet<Relationship>,
}

impl Authorizer {
    /// Checks every relationship against the schema and keeps them.
    ///
    /// # Errors
    ///
    /// [`Error::NotAllowed`] for the first relationship the schema doesn't
    /// allow, so a bad grant fails the deploy instead of being ignored.
    pub fn new(
        schema: Schema,
        relationships: impl IntoIterator<Item = Relationship>,
    ) -> Result<Self, Error> {
        let relationships = relationships
            .into_iter()
            .map(|relationship| allowed(&schema, relationship))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            schema,
            relationships,
        })
    }

    /// Whether `subject` has `permission` on `resource`.
    ///
    /// # Errors
    ///
    /// [`Error::UnknownPermission`] when the resource's type isn't defined,
    /// or `permission` isn't one of its permissions. Naming a relation (a
    /// role) is an error too: code checks permissions, so a new role is a
    /// schema change, not a code change.
    pub fn check(
        &self,
        subject: &Object,
        permission: &str,
        resource: &Object,
    ) -> Result<bool, Error> {
        let unknown = || Error::UnknownPermission {
            resource_type: resource.kind().to_owned(),
            permission: permission.to_owned(),
        };
        let definition = self
            .schema
            .definition(resource.kind())
            .ok_or_else(unknown)?;
        match definition.members.get(permission) {
            Some(Member::Permission(_)) => Ok(self.holds(subject, permission, resource)),
            _ => Err(unknown()),
        }
    }

    /// Whether `subject` holds `name`, a relation or permission the schema
    /// has already been checked to define. The schema has no cycles, so
    /// this ends.
    fn holds(&self, subject: &Object, name: &str, resource: &Object) -> bool {
        let Some(definition) = self.schema.definition(resource.kind()) else {
            return false;
        };
        match definition.members.get(name) {
            Some(Member::Relation(_)) => Relationship::new(resource.clone(), name, subject.clone())
                .is_ok_and(|probe| self.relationships.contains(&probe)),
            Some(Member::Permission(union)) => {
                union.iter().any(|next| self.holds(subject, next, resource))
            }
            None => false,
        }
    }
}

fn allowed(schema: &Schema, relationship: Relationship) -> Result<Relationship, Error> {
    let refuse = |message: String| Error::NotAllowed {
        relationship: relationship.to_string(),
        message,
    };
    let kind = relationship.resource().kind();
    let definition = schema
        .definition(kind)
        .ok_or_else(|| refuse(format!("`{kind}` isn't defined")))?;
    let types = match definition.members.get(relationship.relation()) {
        Some(Member::Relation(types)) => types,
        Some(Member::Permission(_)) => {
            return Err(refuse(format!(
                "`{}` is a permission; only relations are written",
                relationship.relation()
            )));
        }
        None => {
            return Err(refuse(format!(
                "`{kind}` has no relation `{}`",
                relationship.relation()
            )));
        }
    };
    let subject_kind = relationship.subject().kind();
    if types.iter().any(|t| t == subject_kind) {
        Ok(relationship)
    } else {
        Err(refuse(format!(
            "`{kind}#{}` takes {}, not `{subject_kind}`",
            relationship.relation(),
            types.join(" | ")
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn authorizer(relationships: &str) -> Authorizer {
        let schema = Schema::parse(
            "definition user {}
             definition cookbook {
               relation manager: user
               relation editor: user
               permission manage = manager
               permission edit = editor + manager
               permission view = edit
             }",
        )
        .unwrap();
        Authorizer::new(schema, Relationship::parse_lines(relationships).unwrap()).unwrap()
    }

    fn object(text: &str) -> Object {
        text.parse().unwrap()
    }

    #[test]
    fn permissions_follow_relations_and_other_permissions() {
        let authz = authorizer("cookbook:main#manager@user:ann\ncookbook:main#editor@user:bob");
        let main = object("cookbook:main");
        let (ann, bob, cat) = (object("user:ann"), object("user:bob"), object("user:cat"));
        assert!(authz.check(&ann, "manage", &main).unwrap());
        assert!(authz.check(&ann, "view", &main).unwrap());
        assert!(!authz.check(&bob, "manage", &main).unwrap());
        assert!(authz.check(&bob, "edit", &main).unwrap());
        assert!(authz.check(&bob, "view", &main).unwrap());
        assert!(!authz.check(&cat, "view", &main).unwrap());
    }

    #[test]
    fn a_grant_is_for_one_object_only() {
        let authz = authorizer("cookbook:main#manager@user:ann");
        assert!(
            !authz
                .check(&object("user:ann"), "manage", &object("cookbook:other"))
                .unwrap()
        );
    }

    #[test]
    fn no_relationships_grants_nothing() {
        let authz = authorizer("");
        assert!(
            !authz
                .check(&object("user:ann"), "view", &object("cookbook:main"))
                .unwrap()
        );
    }

    #[test]
    fn asking_for_a_role_or_an_unknown_name_is_an_error() {
        let authz = authorizer("cookbook:main#manager@user:ann");
        let ann = object("user:ann");
        for (permission, resource) in [
            ("manager", "cookbook:main"),
            ("delete", "cookbook:main"),
            ("view", "recipe:soup"),
        ] {
            assert!(
                matches!(
                    authz.check(&ann, permission, &object(resource)),
                    Err(Error::UnknownPermission { .. })
                ),
                "{permission} on {resource}"
            );
        }
    }

    #[test]
    fn relationships_the_schema_does_not_allow_are_refused() {
        let schema = Schema::parse(
            "definition user {} definition bot {}
             definition cookbook { relation manager: user permission manage = manager }",
        )
        .unwrap();
        for text in [
            "recipe:soup#manager@user:ann",
            "cookbook:main#owner@user:ann",
            "cookbook:main#manage@user:ann",
            "cookbook:main#manager@bot:ci",
        ] {
            let relationship = text.parse().unwrap();
            assert!(
                matches!(
                    Authorizer::new(schema.clone(), [relationship]),
                    Err(Error::NotAllowed { .. })
                ),
                "{text}"
            );
        }
    }
}
