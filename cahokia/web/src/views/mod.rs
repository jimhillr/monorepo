pub mod about;
pub mod explore;
pub mod family_tree;
pub mod history;
pub mod home;
// Links to `Route`, which only the wasm build has.
#[cfg(target_arch = "wasm32")]
pub mod not_found;
