//! `jimhillr-www`: the jimhillr site's edge Worker (standards decision
//! 0018, amendment of 2026-12-12). Workers static assets serve the
//! prerendered site (`../dist`) for free; `run_worker_first` in
//! `wrangler.toml` sends only the home page and `/preview` here.
//!
//! - [`edge`]: the site's flags and what a page becomes for a visitor,
//!   plain Rust that `cargo test` checks natively.
//! - The wasm glue reads the flag states from the `FLAGS` KV namespace,
//!   checks the visitor's Cloudflare Access cookie when a flag is in
//!   preview, and serves the page with the flagged parts they may not see
//!   taken out.

pub mod edge;

#[cfg(target_arch = "wasm32")]
mod glue;
