//! Compiles in the learner notice (`../docs/privacy/learner-notice.toml`,
//! sparkhill decision 0006 item 6) for the privacy page
//! (`src/pages/privacy.rs`), so the page says exactly what the management
//! app's Worker says, with no TOML parser in the wasm.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

const NOTICE: &str = "../docs/privacy/learner-notice.toml";

#[derive(serde::Deserialize)]
struct Notice {
    version: u32,
    item: Vec<Item>,
}

#[derive(serde::Deserialize)]
struct Item {
    level: u8,
    says: String,
}

fn main() {
    println!("cargo::rerun-if-changed={NOTICE}");
    let text = fs::read_to_string(NOTICE).unwrap_or_else(|e| panic!("{NOTICE}: {e}"));
    let notice: Notice = toml::from_str(&text).unwrap_or_else(|e| panic!("{NOTICE}: {e}"));
    let mut out = format!(
        "/// The learner notice's version.\npub const NOTICE_VERSION: u32 = {};\n\
         /// Each item: its consent level and what it says.\n\
         pub const NOTICE: [(u8, &str); {}] = [\n",
        notice.version,
        notice.item.len()
    );
    for item in &notice.item {
        let _ = writeln!(out, "    ({}, {:?}),", item.level, item.says);
    }
    out.push_str("];\n");
    let dir = env::var("OUT_DIR").unwrap_or_else(|e| panic!("OUT_DIR: {e}"));
    fs::write(Path::new(&dir).join("notice.rs"), out).unwrap_or_else(|e| panic!("notice.rs: {e}"));
}
