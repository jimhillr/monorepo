//! The curators' pages, shared while the management app folds into Cookbook
//! (`cookbook/issues/one-app-with-authz.md`): this crate's own app and
//! `cookbook/web` render the same library from the same code, so neither
//! can drift before this app retires.

pub mod access;
pub mod library;
pub mod views;

#[cfg(target_arch = "wasm32")]
mod server;
#[cfg(target_arch = "wasm32")]
pub use server::ask_server;

use dioxus::prelude::*;

use library::Library;

/// The styles of [`views`], linked by whichever app shows them.
pub const MANAGE_CSS: Asset = asset!("/assets/manage.css");

/// The Auth0 API the access token is for, exactly as the `infra` auth0
/// stack names it (`ManagementApi` in `infra/src/constructs.rs`, decision
/// 0018). It is an identifier, not an address anything calls. The server
/// (`../manage_worker`) checks this audience on every call.
pub const AUDIENCE: &str = "https://jimhillr-cookbook-manage.pages.dev/api";

/// Every recipe and plan in the content the app was built with.
#[must_use]
pub fn load_library() -> Library {
    use cookbook_core::{PlanReader, RecipeReader};
    use cookbook_data_md::embedded::{EmbeddedPlanStore, EmbeddedRecipeStore};
    let recipes = EmbeddedRecipeStore::global().get_all().unwrap_or_default();
    let plans = EmbeddedPlanStore::global().get_all().unwrap_or_default();
    Library::new(&recipes, &plans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_audience_is_the_management_api_infra_makes() {
        // infra/src/constructs.rs, ManagementApi::new("cookbook", ..).identifier
        assert_eq!(AUDIENCE, "https://jimhillr-cookbook-manage.pages.dev/api");
    }
}
