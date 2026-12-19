//! Role-based authorization from a public schema in the repo
//! ([`auth_sdk` decision 0001](../../docs/decisions/0001-roles-in-the-repo-sealed-grants.md),
//! item 7, where it is called `auth_sdk::authz`).
//!
//! A product writes who may do what as a schema in a subset of SpiceDB's
//! language (definitions, relations, and permissions joined with `+`), and
//! code asks for a permission, never a role:
//!
//! ```
//! use auth_sdk_authz::{Authorizer, Object, Relationship, Schema};
//!
//! let schema = Schema::parse(
//!     "definition user {}
//!      definition cookbook {
//!        relation manager: user
//!        relation editor: user
//!        permission manage = manager
//!        permission edit = editor + manager
//!      }",
//! )?;
//! let relationships = Relationship::parse_lines("cookbook:main#editor@user:auth0|abc")?;
//! let authz = Authorizer::new(schema, relationships)?;
//!
//! let user: Object = "user:auth0|abc".parse()?;
//! let cookbook: Object = "cookbook:main".parse()?;
//! assert!(authz.check(&user, "edit", &cookbook)?);
//! assert!(!authz.check(&user, "manage", &cookbook)?);
//! # Ok::<(), auth_sdk_authz::Error>(())
//! ```
//!
//! With the `levels` feature it also reads an app's `authz/levels.toml`
//! ([`levels`]) and keeps the people its admin appoints ([`access`]), the
//! access pattern of
//! [decision 0002](../../docs/decisions/0002-one-admin-appoints-access-levels.md);
//! `d1` adds their store on Cloudflare D1. With `flags` it keeps the
//! app's per-user flags and personas ([`flags`], decision 0007).
//!
//! Without features it has no dependencies, and the check never
//! does I/O, so Workers, `chores` and pane's
//! browser page all build the same check.

#[cfg(feature = "levels")]
pub mod access;
mod check;
mod error;
pub mod examples;
#[cfg(feature = "flags")]
pub mod flags;
pub mod grants;
#[cfg(feature = "levels")]
pub mod levels;
mod lexer;
mod object;
mod schema;
#[cfg(feature = "seal")]
pub mod seal;
#[cfg(kani)]
mod verification;

pub use check::Authorizer;
pub use error::Error;
pub use object::{Object, Relationship};
pub use schema::Schema;
