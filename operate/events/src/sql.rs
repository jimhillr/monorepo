//! The little SQL the log needs, so the same statements run in a Durable
//! Object's SQLite and in `cargo test`'s.

/// A value in or out of a statement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Int(i64),
    Text(String),
}

impl Value {
    #[must_use]
    pub fn int(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            _ => None,
        }
    }

    #[must_use]
    pub fn text(self) -> Option<String> {
        match self {
            Self::Text(t) => Some(t),
            _ => None,
        }
    }
}

impl From<i64> for Value {
    fn from(n: i64) -> Self {
        Self::Int(n)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Self::Int(i64::from(b))
    }
}

impl From<&str> for Value {
    fn from(t: &str) -> Self {
        Self::Text(t.to_owned())
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Self {
        v.map_or(Self::Null, Into::into)
    }
}

pub type Row = Vec<Value>;

/// One SQLite database.
pub trait Sql {
    /// Runs one statement with `?` parameters and answers its rows.
    ///
    /// # Errors
    ///
    /// The database's message.
    fn run(&self, statement: &str, values: Vec<Value>) -> Result<Vec<Row>, String>;
}
