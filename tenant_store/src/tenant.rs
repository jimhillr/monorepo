//! [`Tenant`]: a product's id in the shared database.

use crate::error::{Error, plain_name};

/// A product (`blue_eel`, `bear_down`), never a person (decision 0021
/// item 2). It comes from the Worker's configuration, never a request.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tenant(String);

impl Tenant {
    /// # Errors
    ///
    /// [`Error::BadName`] unless `id` is a plain name.
    pub fn new(id: &str) -> Result<Self, Error> {
        plain_name(id)?;
        Ok(Self(id.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Tenant {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
