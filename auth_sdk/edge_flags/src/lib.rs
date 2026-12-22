//! Edge flags: show a part of a prerendered site to everyone, to
//! previewers only, or to nobody, decided at request time by a small
//! Worker in front of the site's static files (standards decision 0018,
//! amendment of 2026-12-12).
//!
//! - [`flags`]: the three states, the flags a site declares in code, how
//!   stored states resolve against them (failing closed to code defaults)
//!   and the one-minute cache. Plain Rust, checked natively.
//! - `rewrite` (the default `rewrite` feature): removes `data-flag`
//!   elements with `lol_html`.
//! - [`access`]: the Cloudflare Access JWT rules that say who is a
//!   previewer, shared with pane. Plain Rust, checked natively.
//! - [`signin`]: sign-in at the edge (auth_sdk decision 0007 item 3), the
//!   authorization code flow with PKCE, its cookies and the `GET /v1/flags`
//!   answer. Plain Rust, checked natively.
//! - `webcrypto` and `kv` (wasm only): the RS256 signature check with
//!   the Workers runtime's `WebCrypto`, and the Workers KV flag store.
//! - `edge` (wasm only): the Worker glue for `signin`: the three sign-in
//!   paths, the token exchange and the service-binding flags call.

pub mod access;
#[cfg(target_arch = "wasm32")]
pub mod edge;
pub mod flags;
#[cfg(feature = "rewrite")]
pub mod rewrite;
pub mod signin;

#[cfg(target_arch = "wasm32")]
pub mod kv;
#[cfg(target_arch = "wasm32")]
pub mod webcrypto;

pub use flags::{Cache, Flag, FlagStore, State, States, StoreError};
#[cfg(feature = "rewrite")]
pub use rewrite::strip;
