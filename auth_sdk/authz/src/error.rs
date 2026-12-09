//! What can go wrong reading a schema, a relationship or an example, or
//! asking a question the schema can't answer.

use std::fmt;

/// Every error names what it was reading, so a bad schema or grant fails a
/// test or a deploy with a message a person can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The schema text doesn't parse. `line` counts from 1.
    Syntax { line: usize, message: String },
    /// The schema uses SpiceDB syntax outside our subset (arrows,
    /// intersections, exclusions, wildcards, subject relations, caveats).
    Unsupported { line: usize, what: String },
    /// The schema is well formed but means nothing: a duplicate name, a
    /// type or name that isn't defined, or a permission that refers to
    /// itself.
    Invalid { message: String },
    /// A relationship, subject or resource isn't in `type:id` form or
    /// uses characters SpiceDB doesn't allow.
    BadReference { text: String, message: String },
    /// A relationship the schema doesn't allow: an unknown type, a
    /// relation that isn't one, or a subject type the relation doesn't
    /// take.
    NotAllowed {
        relationship: String,
        message: String,
    },
    /// Code asked about a type or permission the schema doesn't define, or
    /// named a relation (a role) where a permission belongs.
    UnknownPermission {
        resource_type: String,
        permission: String,
    },
    /// An example's assertion came out the other way.
    ExampleFailed { line: usize, assertion: String },
    /// A grant file's path is not `<relation>/<handle>.sealed` with a
    /// role-word handle, or its relation isn't on exactly one type.
    Grant { path: String, message: String },
    /// A sealed grant, recipient or opening key is malformed, is for
    /// another product, or doesn't open. Never holds the subject.
    Seal { message: String },
    /// An app's `levels.toml` or its schema breaks the access pattern
    /// (`auth_sdk` decision 0002 item 3): `rule` is AUZ-006 or AUZ-007.
    Levels { rule: String, message: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { line, message } => write!(f, "schema line {line}: {message}"),
            Self::Unsupported { line, what } => write!(
                f,
                "schema line {line}: {what} is outside the supported SpiceDB subset \
                 (definitions, relations and permissions joined with +)"
            ),
            Self::Invalid { message } => write!(f, "schema: {message}"),
            Self::BadReference { text, message } => write!(f, "`{text}`: {message}"),
            Self::NotAllowed {
                relationship,
                message,
            } => write!(f, "relationship `{relationship}`: {message}"),
            Self::UnknownPermission {
                resource_type,
                permission,
            } => write!(
                f,
                "`{resource_type}` has no permission `{permission}` (code checks permissions, \
                 never relations)"
            ),
            Self::ExampleFailed { line, assertion } => {
                write!(f, "example line {line}: `{assertion}` does not hold")
            }
            Self::Grant { path, message } => write!(f, "grant `{path}`: {message}"),
            Self::Seal { message } => write!(f, "sealed grant: {message}"),
            Self::Levels { rule, message } => write!(f, "{rule}: {message}"),
        }
    }
}

impl std::error::Error for Error {}
