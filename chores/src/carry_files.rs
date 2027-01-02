//! `chores carry-files`: a build also holds the files of the build it
//! replaces, so a tab opened before a deploy still finds the parts it loads
//! after it (deploy decision 0005, item 1).
//!
//! Only files named by their contents are carried (`app-dxh1a2b.wasm`, as
//! `dx bundle` names them): such a name never changes meaning, so a carried
//! file can't clash with a new one. Each build lists its own files and the
//! carried ones in [`LIST`], which the next deploy reads from the live site.
//! The page reads it too: a file that isn't on it belongs to a page older
//! than the build before this one (`sparkhill/blue_eel/public/load-again.js`).
//!
//! It runs in a project's release, with no secrets, and runs nothing it
//! downloads. A file is kept only when it has the SHA-256 the list gives, so
//! an error page is never carried. A live site that can't be read never
//! stops a deploy: the build then goes out with its own files alone, as
//! every build did before.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};

/// The list, at the root of the site.
pub const LIST: &str = "build-files.txt";

/// Its first line, by which the page's script knows it from an error page.
pub const FIRST_LINE: &str = "# Files named by their contents";

/// More than any build here has. A longer list is not one of ours.
const MOST_FILES: usize = 300;

#[derive(Debug, clap::Args)]
pub struct Args {
    /// The built site, the folder the deploy uploads.
    #[arg(long)]
    dir: PathBuf,
    /// The live site, such as `https://blue-eel.jimhillr.com`.
    #[arg(long)]
    live: String,
}

/// File paths from the site's root, each with its SHA-256.
type Files = BTreeMap<String, String>;

/// What a build's list says.
#[derive(Debug, Default, PartialEq, Eq)]
struct Listed {
    /// The files the build made.
    own: Files,
    /// Those it carried from the build before it.
    carried: Files,
}

/// Whether `path` is a plain path inside the site to a file named by its
/// contents. The list comes from the network, so nothing else is written.
fn named_by_contents(path: &str) -> bool {
    let plain = path
        .split('/')
        .all(|part| !part.is_empty() && !part.starts_with('.'))
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b));
    let name = path.rsplit('/').next().unwrap_or_default();
    let hash = name
        .rsplit_once("-dxh")
        .and_then(|(_, rest)| rest.split_once('.'))
        .map_or("", |(hash, _)| hash);
    plain && hash.len() >= 8 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

impl Listed {
    /// Reads a list; `None` when `text` isn't one.
    fn read(text: &str) -> Option<Self> {
        let mut listed = Self::default();
        let mut lines = text.lines();
        if !lines.next()?.starts_with(FIRST_LINE) {
            return None;
        }
        for line in lines {
            let mut words = line.split(' ');
            let (kind, sha, path) = (words.next()?, words.next()?, words.next()?);
            let whole = words.next().is_none()
                && sha.len() == 64
                && sha.bytes().all(|b| b.is_ascii_hexdigit())
                && named_by_contents(path);
            let files = match kind {
                "own" if whole => &mut listed.own,
                "carried" if whole => &mut listed.carried,
                _ => return None,
            };
            files.insert(path.to_owned(), sha.to_owned());
        }
        (listed.own.len() + listed.carried.len() <= MOST_FILES).then_some(listed)
    }

    fn write(&self) -> String {
        let mut text = format!("{FIRST_LINE}, for tabs opened before a deploy\n");
        for (kind, files) in [("own", &self.own), ("carried", &self.carried)] {
            for (path, sha) in files {
                let _ = writeln!(text, "{kind} {sha} {path}");
            }
        }
        text
    }

    /// What a build that made `own` should carry from this live one: its own
    /// files, or, when the new build has them all (the same site deployed
    /// again), what it carried itself.
    fn left_for(self, own: &Files) -> Files {
        let same = self.own.keys().all(|path| own.contains_key(path));
        let mut files = if same { self.carried } else { self.own };
        files.retain(|path, _| !own.contains_key(path));
        files
    }
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The files in `dir` named by their contents.
fn own_files(dir: &Path) -> Result<Files> {
    let mut files = Files::new();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder).with_context(|| format!("{}", folder.display()))?;
        for entry in entries {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let at = path.strip_prefix(dir)?.to_string_lossy().into_owned();
            if named_by_contents(&at) {
                files.insert(at, sha256(&fs::read(&path)?));
            }
        }
    }
    Ok(files)
}

/// Downloads each of `paths` from `live` into `to`, all at once, as `0`,
/// `1` and so on. One that fails leaves no file, or one the caller's check
/// refuses.
fn download(live: &str, paths: &[&str], to: &Path) -> Result<()> {
    let mut curl = Command::new("curl");
    curl.args([
        "-fsS",
        "--parallel",
        "--retry",
        "2",
        "--max-time",
        "30",
        "--max-filesize",
        "33554432",
        "-A",
        "jimhillr-deploy",
    ]);
    for (i, path) in paths.iter().enumerate() {
        curl.arg("-o").arg(to.join(i.to_string()));
        curl.arg(format!("{}/{path}", live.trim_end_matches('/')));
    }
    curl.stdin(Stdio::null()).status().context("running curl")?;
    Ok(())
}

pub fn run(args: &Args) -> Result<()> {
    let own = own_files(&args.dir)?;
    ensure!(
        !own.is_empty(),
        "{} holds no file named by its contents, so it isn't a release build",
        args.dir.display()
    );
    let temp = args.dir.join(".carry-files");
    fs::create_dir_all(&temp)?;
    let carried = carry(&args.live, &own, &args.dir, &temp);
    fs::remove_dir_all(&temp)?;
    let listed = Listed {
        own,
        carried: carried?,
    };
    fs::write(args.dir.join(LIST), listed.write())?;
    println!(
        "carry-files: {} files of this build, {} carried from the one before",
        listed.own.len(),
        listed.carried.len()
    );
    Ok(())
}

/// Puts the live build's files in `dir` beside `own`, and returns them.
fn carry(live: &str, own: &Files, dir: &Path, temp: &Path) -> Result<Files> {
    download(live, &[LIST], temp)?;
    let list = fs::read(temp.join("0")).unwrap_or_default();
    let Some(listed) = Listed::read(&String::from_utf8_lossy(&list)) else {
        println!(
            "::warning::carry-files: {live} gave no {LIST}, so a tab open during this deploy may have to reload (expected on a site's first deploy with it)"
        );
        return Ok(Files::new());
    };
    let mut carried = listed.left_for(own);
    let paths: Vec<&str> = carried.keys().map(String::as_str).collect();
    if paths.is_empty() {
        return Ok(carried);
    }
    let parts = temp.join("files");
    fs::create_dir_all(&parts)?;
    download(live, &paths, &parts)?;
    let mut missing = Vec::new();
    for (i, (path, sha)) in carried.iter().enumerate() {
        let bytes = fs::read(parts.join(i.to_string())).unwrap_or_default();
        if sha256(&bytes) != *sha {
            println!(
                "::warning::carry-files: {live}/{path} didn't come whole, so it isn't carried"
            );
            missing.push(path.clone());
            continue;
        }
        let to = dir.join(path);
        if let Some(folder) = to.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::write(&to, bytes)?;
    }
    carried.retain(|path, _| !missing.contains(path));
    Ok(carried)
}

#[cfg(test)]
#[path = "carry_files_tests.rs"]
mod tests;
