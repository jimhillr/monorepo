pub mod about;
pub mod explore;
pub mod family_tree;
pub mod history;
// These link to `Route`, which only the wasm build has.
#[cfg(target_arch = "wasm32")]
pub mod home;
#[cfg(target_arch = "wasm32")]
pub mod not_found;
