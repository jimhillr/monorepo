//! Why a body or a line was refused, for a 400 response or a check's
//! report.

use std::fmt;

/// What is wrong with a value a person or a tool sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The body is over the size limit, in bytes.
    TooBig { max: usize },
    /// The body isn't the JSON the type expects, or has a field it doesn't
    /// know (only what the user typed or picked is accepted, FDBK-003).
    Json(String),
    /// A field has a value outside its rule.
    Field { field: &'static str, rule: String },
    /// A `feedback.jsonl` line, counted from 1, is wrong.
    Line { line: usize, error: Box<Error> },
}

impl Error {
    pub(crate) fn field(field: &'static str, rule: impl Into<String>) -> Self {
        Error::Field {
            field,
            rule: rule.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::TooBig { max } => write!(f, "body is over {max} bytes"),
            Error::Json(error) => write!(f, "{error}"),
            Error::Field { field, rule } => write!(f, "{field} must be {rule}"),
            Error::Line { line, error } => write!(f, "line {line}: {error}"),
        }
    }
}

impl std::error::Error for Error {}
