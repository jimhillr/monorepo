// The `include!`d output of `auth_sdk_authz::flags::codegen` names `::auth_sdk`.
#[cfg(test)]
extern crate self as auth_sdk;

pub mod auth0;
pub mod flags;
pub mod flow;
pub mod provider;
pub mod redirect;

#[cfg(not(target_arch = "wasm32"))]
pub mod native;

#[cfg(target_arch = "wasm32")]
mod page_cache;

#[cfg(target_arch = "wasm32")]
pub mod web;
