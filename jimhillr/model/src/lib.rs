//! The dev plane's shared vocabulary as Rust types
//! ([jimhillr decision 0001](../../docs/decisions/0001-dev-plane-data-model.md)).
//!
//! Closed sets (planes, kinds, domains, review domains) are enums that
//! implement [`Concept`]; open sets (projects, decisions) are checked
//! newtypes loaded from the files that own them. `chores`, pane and the
//! forge gate use these instead of matching strings.

mod concept;
mod decision;
mod domain;
mod facets;
mod product;
mod project;
mod render;

pub use concept::{Concept, UnknownValue};
pub use decision::{BadDecision, DecisionId};
pub use domain::{Domain, ReviewDomain};
pub use facets::{Kind, Plane};
pub use product::{Addresses, OPERATOR_DOMAIN, PRODUCT_FILE, Product, Sender};
pub use project::{Error, Project, ProjectName, projects_from_files};
pub use render::{CONCEPTS_PATH, concepts_page};
