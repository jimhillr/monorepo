//! Compiles in the learner notice (`../docs/privacy/learner-notice.toml`,
//! sparkhill decision 0006 item 6) for the privacy page
//! (`src/pages/privacy.rs`), so the page says exactly what the management
//! app's Worker says, with no TOML parser in the wasm. Its invitations'
//! words go to `/join` (`src/pages/join.rs`, decision 0008 item 8). The
//! school notice's `[home]` list (`../docs/privacy/school-notice.toml`)
//! goes to the privacy page too, as the list a teacher sends home. The
//! expert agreement (`../docs/privacy/expert-agreement.toml`) goes to the
//! page an expert accepts it on (`src/experts/agreement.rs`). It also
//! compiles in the user guide (`../docs/user`) for the help page
//! (`src/pages/help.rs`); a broken link in it fails the build. The native
//! app's servers (`src/native/servers.rs`) come from `../docs/product.toml`.

use std::fmt::Write as _;
use std::path::Path;
use std::{env, fs};

const NOTICE: &str = "../docs/privacy/learner-notice.toml";
const EXPERT_AGREEMENT: &str = "../docs/privacy/expert-agreement.toml";
const SCHOOL_NOTICE: &str = "../docs/privacy/school-notice.toml";

/// The site and the API Worker the native app may ask, as Rust constants.
fn servers() -> String {
    const PRODUCT: &str = "../docs/product.toml";
    println!("cargo::rerun-if-changed={PRODUCT}");
    let text = fs::read_to_string(PRODUCT).unwrap_or_else(|e| panic!("{PRODUCT}: {e}"));
    let product =
        jimhillr_model::Product::parse(&text).unwrap_or_else(|e| panic!("{PRODUCT}: {e}"));
    let api = product
        .api_origin()
        .unwrap_or_else(|| panic!("{PRODUCT}: no api_host"));
    format!(
        "/// Blue Eel's website.\npub const SITE: &str = {:?};\n\
         /// Its API Worker.\nconst API: &str = {api:?};\n",
        product.site_origin()
    )
}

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

/// The expert agreement.
#[derive(serde::Deserialize)]
struct ExpertAgreement {
    version: u32,
    changed: String,
    terms: Vec<String>,
}

/// The expert agreement as Rust constants.
fn expert_agreement() -> String {
    println!("cargo::rerun-if-changed={EXPERT_AGREEMENT}");
    let text =
        fs::read_to_string(EXPERT_AGREEMENT).unwrap_or_else(|e| panic!("{EXPERT_AGREEMENT}: {e}"));
    let agreement: ExpertAgreement =
        toml::from_str(&text).unwrap_or_else(|e| panic!("{EXPERT_AGREEMENT}: {e}"));
    format!(
        "/// The version an expert accepts.\n\
         pub const VERSION: u32 = {};\n\
         /// What that version changed.\n\
         pub const CHANGED: &str = {:?};\n\
         /// What an expert agrees to, in order.\n\
         pub const TERMS: &[&str] = &{:?};\n",
        agreement.version, agreement.changed, agreement.terms
    )
}

/// The school notice: only what the privacy page shows.
#[derive(serde::Deserialize)]
struct SchoolNotice {
    home: Home,
}

#[derive(serde::Deserialize)]
struct Home {
    shares: Vec<String>,
    who_sees: Vec<String>,
    kept: String,
    never: Vec<String>,
}

/// The school notice's `[home]` as Rust constants.
fn school_home() -> String {
    println!("cargo::rerun-if-changed={SCHOOL_NOTICE}");
    let text = fs::read_to_string(SCHOOL_NOTICE).unwrap_or_else(|e| panic!("{SCHOOL_NOTICE}: {e}"));
    let SchoolNotice { home } =
        toml::from_str(&text).unwrap_or_else(|e| panic!("{SCHOOL_NOTICE}: {e}"));
    format!(
        "/// What a school keeps about a learner, from the school notice.\n\
         pub const SCHOOL_SHARES: &[&str] = &{:?};\n\
         pub const SCHOOL_SEES: &[&str] = &{:?};\n\
         pub const SCHOOL_KEPT: &str = {:?};\n\
         pub const SCHOOL_NEVER: &[&str] = &{:?};\n",
        home.shares, home.who_sees, home.kept, home.never
    )
}

#[derive(serde::Deserialize)]
struct Item {
    level: u8,
    says: String,
}

/// Keeps each text apart from every other in a split build (src/parts.rs).
/// Above `-O0`, wasm-ld stores a text that ends another inside it, and the
/// splitter, blanking the longer one, blanks both. This is the linker's own
/// level: rustc and wasm-opt still optimize the code.
fn keep_texts_apart() {
    if env::var_os("CARGO_FEATURE_SPLIT").is_some()
        && env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32")
    {
        println!("cargo::rustc-link-arg-bins=-O0");
    }
}

fn main() {
    keep_texts_apart();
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
    out.push_str(&school_home());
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
    fs::write(
        Path::new(&dir).join("expert_agreement.rs"),
        expert_agreement(),
    )
    .unwrap_or_else(|e| panic!("expert_agreement.rs: {e}"));
    fs::write(Path::new(&dir).join("notice.rs"), out).unwrap_or_else(|e| panic!("notice.rs: {e}"));
    fs::write(Path::new(&dir).join("invitations.rs"), words)
        .unwrap_or_else(|e| panic!("invitations.rs: {e}"));
    fs::write(Path::new(&dir).join("servers.rs"), servers())
        .unwrap_or_else(|e| panic!("servers.rs: {e}"));
    feedback_help::build::embed("../docs/user");
}
