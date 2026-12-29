//! `chores tools`: build, pin, verify and fetch the shared CI tools by
//! sha256 (forge decision 0006 points 2 and 5 to 7; private GitHub plan
//! phase 2, forge decision 0009).
//!
//! `forge/ci/tools.lock` on main is the only thing a job trusts. Each entry
//! names a tool, the source paths its version key covers, the key those
//! paths had when it was built, the binary's sha256 and which forge builds
//! produced those bytes. A job reads the lock from the target branch
//! (`origin/main` by default), never from the change it is checking, so a
//! change can't swap a tool. A binary whose sha256 isn't the pinned one is
//! refused, and nothing falls back to compiling.
//!
//! - `chores tools key <tool>`: the version key at a revision: the sha256 of
//!   `<path> <git tree sha>` lines for the tool's source paths.
//! - `chores tools build <tool>`: a static, reproducible musl build named by
//!   that key, with its sha256 printed.
//! - `chores tools pin <tool> <binary> --built-by <run>`: record the
//!   binary's sha256 for the current key. A second forge's build of the same
//!   key must give the same bytes; a different sha256 is refused as
//!   tampering (decision 0006 point 6).
//! - `chores tools verify <tool> <binary>`: exit 1 unless the binary is the
//!   pinned build.
//! - `chores tools fetch <tool> --store <url> --out <file>`: download the
//!   pinned build from a tool store, verify it, then make it executable.
//!
//! Tool stores (R2, then each forge's registry) are follow-up work; see
//! forge/docs/issues/ci-speed-phase-1-chores-tools.md.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Where the pin file lives, from the repo root.
pub const LOCK_PATH: &str = "forge/ci/tools.lock";

/// The only target the tools are built for (decision 0006 point 2).
pub const TARGET: &str = "x86_64-unknown-linux-musl";

/// A fixed build time, so two builds of one key give the same bytes.
const SOURCE_DATE_EPOCH: &str = "0";

#[derive(Debug, clap::Args)]
pub struct Args {
    #[command(subcommand)]
    pub action: Action,
}

#[derive(Debug, clap::Subcommand)]
pub enum Action {
    /// Print a tool's version key at a revision.
    Key {
        tool: String,
        /// The revision whose source trees make the key.
        #[arg(long, default_value = "HEAD")]
        rev: String,
    },
    /// Build a tool as a static musl binary with --locked and reproducible
    /// flags, named `<tool>-<key>-<target>`, and print its sha256.
    Build {
        tool: String,
        /// Where the binary goes.
        #[arg(long, default_value = "target/tools")]
        out: PathBuf,
    },
    /// Pin a built binary's sha256 for the tool's key at HEAD in
    /// forge/ci/tools.lock. Refuses a different sha256 for a key that is
    /// already pinned.
    Pin {
        tool: String,
        binary: PathBuf,
        /// The build that made it, such as `github:<run id>` or
        /// `gitlab:<pipeline id>`.
        #[arg(long)]
        built_by: String,
    },
    /// Exit 1 unless the binary's sha256 is the one pinned on the lock
    /// revision.
    Verify {
        tool: String,
        binary: PathBuf,
        #[command(flatten)]
        lock: LockSource,
    },
    /// Download the pinned build of a tool from a store
    /// (`<store>/<tool>/<key>/<tool>-<target>`), verify it and make it
    /// executable. Never compiles.
    Fetch {
        tool: String,
        /// The store's base URL (or a `file://` directory).
        #[arg(long)]
        store: String,
        /// Where the binary goes.
        #[arg(long)]
        out: PathBuf,
        #[command(flatten)]
        lock: LockSource,
    },
}

/// Which copy of the lock file to trust.
#[derive(Debug, Clone, clap::Args)]
pub struct LockSource {
    /// Read forge/ci/tools.lock at this revision (decision 0006 point 7:
    /// the target branch, never the change).
    #[arg(long, default_value = "origin/main")]
    pub lock_rev: String,
    /// Read this lock file instead (local runs and tests).
    #[arg(long, conflicts_with = "lock_rev")]
    pub lock_file: Option<PathBuf>,
}

/// forge/ci/tools.lock.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lock {
    #[serde(default, rename = "tool")]
    pub tools: Vec<Tool>,
}

/// One tool in the lock file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    /// The Cargo manifest that builds it, from the repo root.
    pub manifest: String,
    /// Source paths whose trees make the version key: the crate, its path
    /// dependencies and anything its build reads.
    pub paths: Vec<String>,
    /// The key of the pinned build, empty until the first pin.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    /// The pinned binary's sha256, empty until the first pin.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub sha256: String,
    /// The builds that produced exactly these bytes.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub built_by: Vec<String>,
}

impl Lock {
    pub fn parse(text: &str) -> Result<Self> {
        let lock: Self = toml::from_str(text).context("parsing tools.lock")?;
        for t in &lock.tools {
            if t.paths.is_empty() {
                bail!("tools.lock: {} lists no source paths", t.name);
            }
            if !t.sha256.is_empty() && !is_sha256(&t.sha256) {
                bail!("tools.lock: {} has a malformed sha256", t.name);
            }
        }
        Ok(lock)
    }

    pub fn tool(&self, name: &str) -> Result<&Tool> {
        self.tools
            .iter()
            .find(|t| t.name == name)
            .with_context(|| format!("tools.lock has no tool named {name}"))
    }

    /// Record `sha256` as the build of `name` at `key`. The same bytes from
    /// another build add that build; different bytes for a pinned key are
    /// refused.
    pub fn pin(&mut self, name: &str, key: &str, sha256: &str, built_by: &str) -> Result<()> {
        if !is_sha256(sha256) {
            bail!("not a sha256: {sha256}");
        }
        let tool = self
            .tools
            .iter_mut()
            .find(|t| t.name == name)
            .with_context(|| format!("tools.lock has no tool named {name}"))?;
        if tool.key == key && !tool.sha256.is_empty() {
            if tool.sha256 != sha256 {
                bail!(
                    "{name} at key {key} is pinned as {} but this build is {sha256}: \
                     two builds of one key differ, so neither is trusted \
                     (forge decision 0006 point 6). Open an issue file.",
                    tool.sha256
                );
            }
            if !tool.built_by.iter().any(|b| b == built_by) {
                tool.built_by.push(built_by.to_string());
            }
            return Ok(());
        }
        tool.key = key.to_string();
        tool.sha256 = sha256.to_string();
        tool.built_by = vec![built_by.to_string()];
        Ok(())
    }

    /// The lock file as text, with the header that says what it is.
    pub fn render(&self) -> Result<String> {
        let body = toml::to_string(self).context("writing tools.lock")?;
        Ok(format!("{HEADER}\n{body}"))
    }
}

const HEADER: &str = "\
# Pinned builds of the shared CI tools (forge decision 0006 point 6).
# CI runs a tool only when its sha256 matches this file on main; it never
# falls back to compiling. Written by `chores tools pin`; see
# chores/src/tools.rs and forge/ci/README.md.";

pub fn is_sha256(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest.iter() {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// The version key from `(path, tree sha)` pairs: order-independent, so the
/// lock's path order doesn't matter.
pub fn key_from_trees(trees: &[(String, String)]) -> String {
    let mut lines: Vec<String> = trees.iter().map(|(p, t)| format!("{p} {t}\n")).collect();
    lines.sort();
    sha256_hex(lines.concat().as_bytes())
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .context("running git")?;
    if !out.status.success() {
        bail!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// A tool's version key at `rev`.
pub fn key(root: &Path, tool: &Tool, rev: &str) -> Result<String> {
    let mut trees = Vec::new();
    for p in &tool.paths {
        let tree = git(root, &["rev-parse", &format!("{rev}:{p}")])
            .with_context(|| format!("{} source path {p} at {rev}", tool.name))?;
        trees.push((p.clone(), tree));
    }
    Ok(key_from_trees(&trees))
}

/// The lock file in the working tree (what `pin` edits).
fn read_working_lock(root: &Path) -> Result<Lock> {
    let path = root.join(LOCK_PATH);
    let text = std::fs::read_to_string(&path).with_context(|| format!("reading {LOCK_PATH}"))?;
    Lock::parse(&text)
}

/// The lock a job trusts.
pub fn read_lock(root: &Path, source: &LockSource) -> Result<Lock> {
    let text = match &source.lock_file {
        Some(f) => {
            std::fs::read_to_string(f).with_context(|| format!("reading {}", f.display()))?
        }
        None => git(root, &["show", &format!("{}:{LOCK_PATH}", source.lock_rev)])?,
    };
    Lock::parse(&text)
}

/// Why a binary isn't the pinned build, or `None` when it is.
pub fn mismatch(tool: &Tool, bytes: &[u8]) -> Option<String> {
    if tool.sha256.is_empty() {
        return Some(format!("{} has no pinned build yet", tool.name));
    }
    let got = sha256_hex(bytes);
    (got != tool.sha256).then(|| {
        format!(
            "{} sha256 {got} is not the pinned {} (key {})",
            tool.name, tool.sha256, tool.key
        )
    })
}

/// The store path of a pinned build.
pub fn store_url(store: &str, tool: &Tool) -> String {
    format!(
        "{}/{}/{}/{}-{TARGET}",
        store.trim_end_matches('/'),
        tool.name,
        tool.key,
        tool.name
    )
}

/// The flags that make two builds of one key byte-identical.
/// Paths are remapped (the checkout and cargo's registry differ per runner).
pub fn reproducible_rustflags(root: &Path) -> String {
    let cargo_home = std::env::var("CARGO_HOME")
        .ok()
        .or_else(|| std::env::var("HOME").ok().map(|h| format!("{h}/.cargo")))
        .unwrap_or_default();
    let mut flags = format!("--remap-path-prefix={}=/src", root.display());
    if !cargo_home.is_empty() {
        let _ = write!(flags, " --remap-path-prefix={cargo_home}=/cargo");
    }
    flags.push_str(" -C strip=symbols -C target-feature=+crt-static");
    flags
}

/// The fixed path every build runs from. Cargo hashes the absolute path of
/// path dependencies outside the crate (`../auth_sdk/authz`) into symbol
/// metadata, so two checkouts at different paths give different bytes even
/// with paths remapped (measured 2026-12-20). Building through a symlink at
/// one path on every runner makes them match.
pub const BUILD_PATH: &str = "/tmp/jimhillr-tools-src";

#[cfg(unix)]
fn link_build_path(root: &Path) -> Result<PathBuf> {
    let link = PathBuf::from(BUILD_PATH);
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(root, &link)
        .with_context(|| format!("linking {BUILD_PATH} to {}", root.display()))?;
    Ok(link)
}

#[cfg(not(unix))]
fn link_build_path(_root: &Path) -> Result<PathBuf> {
    bail!("tools are built on Linux only")
}

fn build(root: &Path, tool: &Tool, out: &Path) -> Result<PathBuf> {
    let key = key(root, tool, "HEAD")?;
    let src = link_build_path(root)?;
    let target_dir = src.join("target/tools-build");
    let status = Command::new("cargo")
        .current_dir(&src)
        .args(["build", "--release", "--locked", "--target", TARGET])
        .arg("--manifest-path")
        .arg(src.join(&tool.manifest))
        .arg("--target-dir")
        .arg(&target_dir)
        .env("RUSTFLAGS", reproducible_rustflags(&src))
        .env("SOURCE_DATE_EPOCH", SOURCE_DATE_EPOCH)
        .env("CARGO_INCREMENTAL", "0")
        .status()
        .context("running cargo (is the x86_64-unknown-linux-musl target installed?)")?;
    if !status.success() {
        bail!("cargo build of {} failed", tool.name);
    }
    let built = target_dir.join(TARGET).join("release").join(&tool.name);
    std::fs::create_dir_all(out)?;
    let dest = out.join(format!("{}-{key}-{TARGET}", tool.name));
    std::fs::copy(&built, &dest)
        .with_context(|| format!("copying {} to {}", built.display(), dest.display()))?;
    Ok(dest)
}

fn download(url: &str, dest: &Path) -> Result<()> {
    let status = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--location",
            "--proto",
            "=https,file",
        ])
        .arg("--output")
        .arg(dest)
        .arg(url)
        .status()
        .context("running curl")?;
    if !status.success() {
        bail!("downloading {url} failed");
    }
    Ok(())
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
    Ok(())
}

#[cfg(not(unix))]
fn make_executable(_path: &Path) -> Result<()> {
    Ok(())
}

fn fetch(root: &Path, name: &str, store: &str, out: &Path, source: &LockSource) -> Result<bool> {
    let lock = read_lock(root, source)?;
    let tool = lock.tool(name)?;
    if tool.sha256.is_empty() {
        eprintln!("tools: {name} has no pinned build yet; nothing to fetch");
        return Ok(false);
    }
    let partial = out.with_extension("partial");
    download(&store_url(store, tool), &partial)?;
    let bytes = std::fs::read(&partial)?;
    if let Some(why) = mismatch(tool, &bytes) {
        let _ = std::fs::remove_file(&partial);
        eprintln!("tools: refused: {why}");
        return Ok(false);
    }
    make_executable(&partial)?;
    std::fs::rename(&partial, out)?;
    println!("{} {name} {}", tool.sha256, out.display());
    Ok(true)
}

/// Runs a `chores tools` command; false means exit 1.
pub fn run(root: &Path, args: &Args) -> Result<bool> {
    match &args.action {
        Action::Key { tool, rev } => {
            let lock = read_working_lock(root)?;
            println!("{}", key(root, lock.tool(tool)?, rev)?);
        }
        Action::Build { tool, out } => {
            let lock = read_working_lock(root)?;
            let dest = build(root, lock.tool(tool)?, &root.join(out))?;
            let bytes = std::fs::read(&dest)?;
            println!("{}  {}", sha256_hex(&bytes), dest.display());
        }
        Action::Pin {
            tool,
            binary,
            built_by,
        } => {
            let mut lock = read_working_lock(root)?;
            let k = key(root, lock.tool(tool)?, "HEAD")?;
            let bytes =
                std::fs::read(binary).with_context(|| format!("reading {}", binary.display()))?;
            lock.pin(tool, &k, &sha256_hex(&bytes), built_by)?;
            std::fs::write(root.join(LOCK_PATH), lock.render()?)?;
            println!("pinned {tool} at key {k}");
        }
        Action::Verify { tool, binary, lock } => {
            let lock = read_lock(root, lock)?;
            let bytes =
                std::fs::read(binary).with_context(|| format!("reading {}", binary.display()))?;
            if let Some(why) = mismatch(lock.tool(tool)?, &bytes) {
                eprintln!("tools: refused: {why}");
                return Ok(false);
            }
            println!("{tool}: pinned build");
        }
        Action::Fetch {
            tool,
            store,
            out,
            lock,
        } => return fetch(root, tool, store, out, lock),
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lock() -> Lock {
        Lock::parse(
            r#"
[[tool]]
name = "chores"
manifest = "chores/Cargo.toml"
paths = ["chores", "auth_sdk/authz"]
"#,
        )
        .unwrap_or_default()
    }

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn sha256_of_known_input() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn key_ignores_path_order() {
        let a = vec![
            ("x".to_string(), "1".to_string()),
            ("y".to_string(), "2".to_string()),
        ];
        let b = vec![
            ("y".to_string(), "2".to_string()),
            ("x".to_string(), "1".to_string()),
        ];
        assert_eq!(key_from_trees(&a), key_from_trees(&b));
        let c = vec![
            ("x".to_string(), "1".to_string()),
            ("y".to_string(), "3".to_string()),
        ];
        assert_ne!(key_from_trees(&a), key_from_trees(&c));
    }

    #[test]
    fn unpinned_tool_is_refused() {
        let l = lock();
        let t = l.tool("chores").ok();
        assert!(t.is_some_and(|t| mismatch(t, b"x").is_some()));
    }

    #[test]
    fn pin_then_verify() -> Result<()> {
        let mut l = lock();
        let sha = sha256_hex(b"binary");
        l.pin("chores", "k1", &sha, "github:1")?;
        let t = l.tool("chores")?;
        assert_eq!(mismatch(t, b"binary"), None);
        assert!(mismatch(t, b"other").is_some());
        Ok(())
    }

    #[test]
    fn second_forge_with_same_bytes_is_added() -> Result<()> {
        let mut l = lock();
        l.pin("chores", "k1", A, "github:1")?;
        l.pin("chores", "k1", A, "gitlab:2")?;
        l.pin("chores", "k1", A, "gitlab:2")?;
        assert_eq!(l.tool("chores")?.built_by, vec!["github:1", "gitlab:2"]);
        Ok(())
    }

    #[test]
    fn different_bytes_for_one_key_are_refused() -> Result<()> {
        let mut l = lock();
        l.pin("chores", "k1", A, "github:1")?;
        assert!(l.pin("chores", "k1", B, "gitlab:2").is_err());
        assert_eq!(l.tool("chores")?.sha256, A);
        Ok(())
    }

    #[test]
    fn new_key_replaces_the_pin() -> Result<()> {
        let mut l = lock();
        l.pin("chores", "k1", A, "github:1")?;
        l.pin("chores", "k2", B, "gitlab:3")?;
        let t = l.tool("chores")?;
        assert_eq!((t.key.as_str(), t.sha256.as_str()), ("k2", B));
        assert_eq!(t.built_by, vec!["gitlab:3"]);
        Ok(())
    }

    #[test]
    fn malformed_pins_are_rejected() {
        let mut l = lock();
        assert!(l.pin("chores", "k1", "nope", "github:1").is_err());
        assert!(l.pin("ghost", "k1", A, "github:1").is_err());
        assert!(Lock::parse("[[tool]]\nname=\"x\"\nmanifest=\"x\"\npaths=[]\n").is_err());
        assert!(
            Lock::parse("[[tool]]\nname=\"x\"\nmanifest=\"x\"\npaths=[\"x\"]\nsha256=\"zz\"\n")
                .is_err()
        );
    }

    #[test]
    fn render_round_trips() -> Result<()> {
        let mut l = lock();
        l.pin("chores", "k1", A, "github:1")?;
        let text = l.render()?;
        assert!(text.starts_with("# Pinned builds"));
        assert_eq!(Lock::parse(&text)?, l);
        Ok(())
    }

    #[test]
    fn store_url_names_tool_key_and_target() -> Result<()> {
        let mut l = lock();
        l.pin("chores", "k1", A, "github:1")?;
        assert_eq!(
            store_url("https://tools.example/", l.tool("chores")?),
            "https://tools.example/chores/k1/chores-x86_64-unknown-linux-musl"
        );
        Ok(())
    }

    #[test]
    fn the_repo_lock_parses_and_every_path_exists() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let l = Lock::parse(&std::fs::read_to_string(root.join(LOCK_PATH))?)?;
        assert!(l.tool("chores").is_ok());
        for t in &l.tools {
            assert!(root.join(&t.manifest).is_file(), "{} manifest", t.name);
            for p in &t.paths {
                assert!(root.join(p).exists(), "{} path {p}", t.name);
            }
        }
        Ok(())
    }

    /// The path dependencies `manifest` names, each with its own.
    fn path_dependencies(manifest: &Path, found: &mut Vec<PathBuf>) -> Result<()> {
        let folder = manifest.parent().context("a manifest is in a folder")?;
        let text = std::fs::read_to_string(manifest)
            .with_context(|| format!("reading {}", manifest.display()))?;
        let table: toml::Table = toml::from_str(&text)?;
        let workspace = table.get("workspace").and_then(toml::Value::as_table);
        let members = workspace.and_then(|w| w.get("members")?.as_array());
        let mut next: Vec<PathBuf> = members
            .into_iter()
            .flatten()
            .filter_map(|m| Some(folder.join(m.as_str()?)))
            .collect();
        for owner in [Some(&table), workspace].into_iter().flatten() {
            for kind in ["dependencies", "build-dependencies"] {
                let deps = owner.get(kind).and_then(toml::Value::as_table);
                for dep in deps.into_iter().flat_map(toml::Table::values) {
                    if let Some(path) = dep.get("path").and_then(toml::Value::as_str) {
                        next.push(folder.join(path));
                    }
                }
            }
        }
        for dir in next {
            let dir = dir.canonicalize()?;
            if !found.contains(&dir) {
                found.push(dir.clone());
                path_dependencies(&dir.join("Cargo.toml"), found)?;
            }
        }
        Ok(())
    }

    /// A path dependency the key doesn't cover would let CI run a CLI built
    /// before that dependency changed.
    #[test]
    fn every_key_covers_the_path_dependencies() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .canonicalize()?;
        let l = Lock::parse(&std::fs::read_to_string(root.join(LOCK_PATH))?)?;
        for t in &l.tools {
            let mut found = Vec::new();
            path_dependencies(&root.join(&t.manifest), &mut found)?;
            for dir in found {
                assert!(
                    t.paths.iter().any(|p| dir.starts_with(root.join(p))),
                    "tools.lock: {} depends on {}, which its paths leave out",
                    t.name,
                    dir.display()
                );
            }
        }
        Ok(())
    }

    /// The prebuilt CLIs action computes the key in shell, so a job needs no
    /// CLI to fetch one. It has to be the same key.
    #[test]
    fn the_actions_shell_key_is_this_key() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let action =
            std::fs::read_to_string(root.join(".github/actions/prebuilt-clis/action.yml"))?;
        let function: String = action
            .lines()
            .skip_while(|l| !l.contains("tool_key() {"))
            .take_while(|l| {
                l.trim() != "# Downloaded to its own name, and renamed only once it is verified."
            })
            .fold(String::new(), |text, l| text + l + "\n");
        let l = Lock::parse(&std::fs::read_to_string(root.join(LOCK_PATH))?)?;
        for t in &l.tools {
            let out = Command::new("bash")
                .args(["-c", &format!("{function}\ntool_key {}", t.name)])
                .current_dir(&root)
                .output()?;
            assert_eq!(
                String::from_utf8_lossy(&out.stdout).trim(),
                key(&root, t, "HEAD")?,
                "{}",
                t.name
            );
        }
        Ok(())
    }

    /// tools-clis.yml and pull-request-ci.yml build a CLI with
    /// `cargo build --manifest-path <tool>/Cargo.toml --bin <tool>`.
    #[test]
    fn every_tool_builds_from_its_own_folder() -> Result<()> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let l = Lock::parse(&std::fs::read_to_string(root.join(LOCK_PATH))?)?;
        for t in &l.tools {
            assert_eq!(t.manifest, format!("{}/Cargo.toml", t.name), "{}", t.name);
            assert!(t.paths.contains(&t.name), "{} keys its own folder", t.name);
        }
        Ok(())
    }

    #[test]
    fn fetch_verifies_before_installing() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let store = dir.path().join("store");
        let mut l = lock();
        l.pin("chores", "k1", &sha256_hex(b"good"), "github:1")?;
        let lock_file = dir.path().join("tools.lock");
        std::fs::write(&lock_file, l.render()?)?;
        let src = LockSource {
            lock_rev: String::new(),
            lock_file: Some(lock_file),
        };
        let dest = store.join("chores/k1");
        std::fs::create_dir_all(&dest)?;
        let bin = dest.join(format!("chores-{TARGET}"));
        let url = format!("file://{}", store.display());
        let out = dir.path().join("chores");

        std::fs::write(&bin, b"evil")?;
        assert!(!fetch(dir.path(), "chores", &url, &out, &src)?);
        assert!(!out.exists());

        std::fs::write(&bin, b"good")?;
        assert!(fetch(dir.path(), "chores", &url, &out, &src)?);
        assert_eq!(std::fs::read(&out)?, b"good");
        Ok(())
    }
}
