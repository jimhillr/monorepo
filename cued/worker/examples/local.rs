//! Serves Cued on this machine with a stand-in tenant and stand-in title
//! sources, for the web app's browser test (`../web/tests/`) and for anyone
//! trying it. Build the web app first (`mise run release` in `../web`), then
//! `cargo run --example local [port] [the web app's folder]`.
//!
//! It prints Cued's address once it answers. `test-tenant token --dir
//! target/local/tenant` then signs for any made-up account.

#[path = "../tests/support/mod.rs"]
mod support;

use support::local::{Local, wait_for};

fn main() -> support::Result<()> {
    let mut args = std::env::args().skip(1);
    let port = args.next().map(|port| port.parse()).transpose()?;
    let web = args.next().unwrap_or_else(|| "../web/dist/public".into());
    let web = std::path::absolute(web)?;
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/target/local");
    let local = Local::start(dir.into(), &web, port.unwrap_or(0))?;
    println!("Cued is at {}", local.url);
    wait_for(local)
}
