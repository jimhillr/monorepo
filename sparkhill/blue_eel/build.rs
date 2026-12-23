//! Compiles in the learner notice (`../docs/privacy/learner-notice.toml`,
//! sparkhill decision 0006 item 6) for the privacy page
//! (`src/pages/privacy.rs`), so the page says exactly what the management
//! app's Worker says, with no TOML parser in the wasm. Its invitations'
//! words go to `/join` (`src/pages/join.rs`, decision 0008 item 8). It also
//! compiles in the user guide (`../docs/user`) for the help page
//! (`src/pages/help.rs`); a broken link in it fails the build.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

const NOTICE: &str = "../docs/privacy/learner-notice.toml";

#[derive(serde::Deserialize)]
struct Notice {
    version: u32,
    item: Vec<Item>,
    #[serde(default)]
    invitation: Vec<Invitation>,
}

#[derive(serde::Deserialize)]
struct Invitation {
    kind: String,
    title: String,
    asks: String,
    shares: Vec<String>,
    never: Vec<String>,
    days: u32,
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
    let mut words = format!(
        "/// Each invitation's words: kind, title, asks, shares, never, days.\n\
         pub const INVITATIONS: [InvitationWords; {}] = [\n",
        notice.invitation.len()
    );
    for i in &notice.invitation {
        let _ = writeln!(
            words,
            "    InvitationWords {{ kind: {:?}, title: {:?}, asks: {:?}, shares: &{:?}, never: &{:?}, days: {} }},",
            i.kind, i.title, i.asks, i.shares, i.never, i.days
        );
    }
    words.push_str("];\n");
    let dir = env::var("OUT_DIR").unwrap_or_else(|e| panic!("OUT_DIR: {e}"));
    fs::write(Path::new(&dir).join("notice.rs"), out).unwrap_or_else(|e| panic!("notice.rs: {e}"));
    fs::write(Path::new(&dir).join("invitations.rs"), words)
        .unwrap_or_else(|e| panic!("invitations.rs: {e}"));
    feedback_help::build::embed("../docs/user");
}
