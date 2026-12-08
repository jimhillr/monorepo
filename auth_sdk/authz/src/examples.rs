//! A schema's examples: relationships and the answers they must give,
//! kept beside the schema (`<project>/authz/examples.txt`) so a schema
//! change that alters who may do what fails a test.
//!
//! One item a line; blank lines and lines starting with `//` are skipped:
//!
//! ```text
//! cookbook:main#manager@user:ann
//! allow cookbook:main#edit@user:ann
//! deny cookbook:main#manage@user:bob
//! ```
//!
//! A plain line is a relationship. `allow` and `deny` lines are checks,
//! written like relationships with a permission in place of the relation.

use crate::{Authorizer, Error, Object, Relationship, Schema};

/// Loads the examples' relationships into `schema` and runs every check.
/// Answers how many checks ran.
///
/// # Errors
///
/// The first line that doesn't parse or isn't allowed by the schema, an
/// [`Error::ExampleFailed`] for the first check that came out the other
/// way, or an [`Error::Invalid`] when the examples hold no checks.
pub fn run(schema: &Schema, examples: &str) -> Result<usize, Error> {
    let mut relationships = Vec::new();
    let mut checks = Vec::new();
    for (index, line) in examples.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(check) = line.strip_prefix("allow ") {
            checks.push((index + 1, true, check.trim()));
        } else if let Some(check) = line.strip_prefix("deny ") {
            checks.push((index + 1, false, check.trim()));
        } else {
            relationships.push(line.parse::<Relationship>()?);
        }
    }
    if checks.is_empty() {
        return Err(Error::Invalid {
            message: "the examples hold no `allow` or `deny` checks".to_owned(),
        });
    }
    let authorizer = Authorizer::new(schema.clone(), relationships)?;
    for (line, expected, text) in &checks {
        let (resource, permission, subject) = split_check(text)?;
        if authorizer.check(&subject, &permission, &resource)? != *expected {
            let verb = if *expected { "allow" } else { "deny" };
            return Err(Error::ExampleFailed {
                line: *line,
                assertion: format!("{verb} {text}"),
            });
        }
    }
    Ok(checks.len())
}

/// `type:id#permission@type:id` as its three parts. Permissions follow the
/// same name rules as relations, so the relationship parser reads it.
fn split_check(text: &str) -> Result<(Object, String, Object), Error> {
    let parsed: Relationship = text.parse()?;
    Ok((
        parsed.resource().clone(),
        parsed.relation().to_owned(),
        parsed.subject().clone(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn schema() -> Schema {
        Schema::parse(
            "definition user {}
             definition cookbook {
               relation manager: user
               relation editor: user
               permission manage = manager
               permission edit = editor + manager
             }",
        )
        .unwrap()
    }

    #[test]
    fn passing_examples_count_their_checks() {
        let examples = "// Ann manages\ncookbook:main#manager@user:ann\n\nallow cookbook:main#edit@user:ann\ndeny cookbook:main#manage@user:bob\n";
        assert_eq!(run(&schema(), examples), Ok(2));
    }

    #[test]
    fn a_wrong_answer_names_its_line() {
        let examples = "cookbook:main#editor@user:bob\nallow cookbook:main#manage@user:bob";
        assert_eq!(
            run(&schema(), examples),
            Err(Error::ExampleFailed {
                line: 2,
                assertion: "allow cookbook:main#manage@user:bob".into()
            })
        );
    }

    #[test]
    fn examples_without_checks_are_refused() {
        assert!(matches!(
            run(&schema(), "cookbook:main#manager@user:ann"),
            Err(Error::Invalid { .. })
        ));
    }

    #[test]
    fn a_check_must_name_a_permission() {
        assert!(matches!(
            run(&schema(), "allow cookbook:main#manager@user:ann"),
            Err(Error::UnknownPermission { .. })
        ));
    }
}
