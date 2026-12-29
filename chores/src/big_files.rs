//! Big files go in Git LFS (forge decision 0021, points 1 and 8), so
//! clones, the relay and the gate never carry big bytes and main's history
//! stays small. Rules (standards/docs/big-files.md):
//!
//!   BIG-001  A tracked ordinary blob of 1 MiB or more that isn't listed
//!            in `forge/big-files.toml`.
//!   BIG-002  A tracked file that a `.gitattributes` sends to LFS
//!            (`filter=lfs`) but whose blob is not a valid LFS pointer.
//!   BIG-003  With a base: the change adds more than 10 MiB of ordinary
//!            blobs in total (listed files count too).
//!   BIG-004  `forge/big-files.toml` has an entry with no reason, a
//!            duplicate, or a file that no longer needs it.
//!
//! BIG-001, BIG-002 and BIG-004 read the whole index, so main passes only
//! with a correct list and a branch fails as soon as it adds a big blob.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

/// BIG-001: the largest ordinary blob, exclusive.
pub const FILE_LIMIT: u64 = 1 << 20;
/// BIG-003: the most ordinary blob bytes one change may add.
pub const CHANGE_LIMIT: u64 = 10 << 20;
/// The list of files allowed to stay big ordinary blobs.
pub const LIST: &str = "forge/big-files.toml";
/// Git LFS pointers are always smaller than this (the spec's limit).
const POINTER_MAX: u64 = 1024;

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllowList {
    #[serde(default)]
    pub file: Vec<Allowed>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Allowed {
    /// From the repo root.
    pub path: String,
    /// Why it stays an ordinary blob; reviewed like code.
    #[serde(default)]
    pub reason: String,
}

/// One tracked file as the check sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tracked {
    pub path: String,
    /// Size of the blob git stores (a pointer's size for an LFS file).
    pub size: u64,
    /// A `.gitattributes` gives it `filter=lfs`.
    pub lfs: bool,
    /// Its blob is a valid LFS pointer.
    pub pointer: bool,
}

#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct Problem {
    pub rule: &'static str,
    pub path: String,
    pub message: String,
}

#[derive(Debug, Default, Serialize, PartialEq, Eq)]
pub struct Report {
    pub problems: Vec<Problem>,
    /// Files on the list, still needed.
    pub listed: usize,
    /// With a base: ordinary blob bytes the change adds.
    pub added_bytes: Option<u64>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }
}

/// Size for people: "1.3 MiB", "512 KiB".
pub fn human(bytes: u64) -> String {
    #[expect(clippy::cast_precision_loss, reason = "display only")]
    let b = bytes as f64;
    if bytes >= 1 << 20 {
        format!("{:.1} MiB", b / f64::from(1u32 << 20))
    } else if bytes >= 1 << 10 {
        format!("{:.0} KiB", b / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

/// A Git LFS pointer file (<https://github.com/git-lfs/git-lfs/blob/main/docs/spec.md>):
/// `key value` lines ending in `\n`, `version` first, the rest sorted, with
/// a `sha256:` oid and a decimal size, all under 1024 bytes.
pub fn is_pointer(blob: &[u8]) -> bool {
    if blob.len() as u64 >= POINTER_MAX || !blob.ends_with(b"\n") {
        return false;
    }
    let Ok(text) = std::str::from_utf8(blob) else {
        return false;
    };
    let mut lines = text.lines();
    if !matches!(
        lines.next(),
        Some(
            "version https://git-lfs.github.com/spec/v1"
                | "version https://hawser.github.com/spec/v1"
        )
    ) {
        return false;
    }
    let (mut oid, mut size, mut last) = (false, false, String::new());
    for line in lines {
        let Some((key, value)) = line.split_once(' ') else {
            return false;
        };
        if key <= last.as_str() || key.is_empty() {
            return false;
        }
        match key {
            "oid" => {
                let Some(hex) = value.strip_prefix("sha256:") else {
                    return false;
                };
                if hex.len() != 64
                    || !hex
                        .bytes()
                        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
                {
                    return false;
                }
                oid = true;
            }
            "size" => {
                if value.is_empty() || !value.bytes().all(|c| c.is_ascii_digit()) {
                    return false;
                }
                size = true;
            }
            _ => {}
        }
        key.clone_into(&mut last);
    }
    oid && size
}

const HOW_TO_LFS: &str = "commit it as an LFS file instead: add its pattern to the nearest \
     .gitattributes (`git lfs track '*.ext'`), then `git rm --cached -- '{path}' && git add -- '{path}'` \
     and commit. If it truly must stay an ordinary blob, list it in forge/big-files.toml with a reason \
     (standards/docs/big-files.md)";

/// BIG-001, BIG-002 and BIG-004 over every tracked file.
pub fn check_tree(tracked: &[Tracked], list: &AllowList) -> (Vec<Problem>, usize) {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    let mut listed = BTreeMap::new();
    for entry in &list.file {
        if !seen.insert(entry.path.as_str()) {
            problems.push(Problem {
                rule: "BIG-004",
                path: entry.path.clone(),
                message: format!("{LIST} lists it twice; delete one entry"),
            });
        }
        if entry.reason.trim().is_empty() {
            problems.push(Problem {
                rule: "BIG-004",
                path: entry.path.clone(),
                message: format!("{LIST} lists it with no reason; say why it can't be an LFS file"),
            });
        }
        listed.insert(entry.path.as_str(), false);
    }
    for file in tracked {
        let fix = HOW_TO_LFS.replace("{path}", &file.path);
        let on_list = listed.contains_key(file.path.as_str());
        if file.lfs && !file.pointer {
            if on_list {
                listed.insert(file.path.as_str(), true);
                continue;
            }
            problems.push(Problem {
                rule: "BIG-002",
                path: file.path.clone(),
                message: format!(
                    "a .gitattributes sends it to Git LFS, but git holds it as a {} ordinary blob, \
                     not an LFS pointer (was Git LFS installed when it was added?). Install Git LFS \
                     (`git lfs install`), then `git rm --cached -- '{}' && git add -- '{}'` and commit; \
                     `git add --renormalize .` fixes every such file",
                    human(file.size),
                    file.path,
                    file.path
                ),
            });
        } else if !file.pointer && file.size >= FILE_LIMIT {
            if on_list {
                listed.insert(file.path.as_str(), true);
                continue;
            }
            problems.push(Problem {
                rule: "BIG-001",
                path: file.path.clone(),
                message: format!(
                    "{} ordinary blob; files of {} or more go in Git LFS (forge decision 0021). Fix: {fix}",
                    human(file.size),
                    human(FILE_LIMIT)
                ),
            });
        }
    }
    let mut still = 0;
    for (path, needed) in listed {
        if needed {
            still += 1;
        } else {
            problems.push(Problem {
                rule: "BIG-004",
                path: path.to_string(),
                message: format!(
                    "{LIST} lists it, but it is not a tracked ordinary blob of {} or more \
                     (gone, smaller, or now in LFS); delete its entry",
                    human(FILE_LIMIT)
                ),
            });
        }
    }
    (problems, still)
}

/// BIG-003: the ordinary blob bytes a change adds, from the sizes of the
/// blobs it adds or changes (LFS pointers don't count).
pub fn check_change(added: &[Tracked]) -> (Option<Problem>, u64) {
    let total: u64 = added.iter().filter(|f| !f.pointer).map(|f| f.size).sum();
    let problem = (total > CHANGE_LIMIT).then(|| {
        let mut biggest: Vec<&Tracked> = added.iter().filter(|f| !f.pointer).collect();
        biggest.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path)));
        let top = biggest
            .iter()
            .take(5)
            .map(|f| format!("{} ({})", f.path, human(f.size)))
            .collect::<Vec<_>>()
            .join(", ");
        Problem {
            rule: "BIG-003",
            path: String::new(),
            message: format!(
                "this change adds {} of ordinary blobs, over the {} limit: the relay and the gate \
                 carry every byte, and once landed they stay in main's history for good. Move big \
                 files to Git LFS or split the change. Largest: {top}",
                human(total),
                human(CHANGE_LIMIT)
            ),
        }
    });
    (problem, total)
}

pub fn render(report: &Report) -> String {
    let mut out = String::new();
    for p in &report.problems {
        if p.path.is_empty() {
            let _ = writeln!(out, "error[{}] {}", p.rule, p.message);
        } else {
            let _ = writeln!(out, "error[{}] {}: {}", p.rule, p.path, p.message);
        }
    }
    if report.ok() {
        let added = report
            .added_bytes
            .map(|b| format!(", change adds {} of ordinary blobs", human(b)))
            .unwrap_or_default();
        let _ = writeln!(
            out,
            "big files: ok ({} listed in {LIST}{added})",
            report.listed
        );
    }
    out
}

// ---- git ------------------------------------------------------------------

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .with_context(|| format!("running git {}", args.join(" ")))?;
    ensure!(
        out.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(out.stdout)
}

/// Run git with `input` on stdin.
fn git_stdin(root: &Path, args: &[&str], input: &[u8]) -> Result<Vec<u8>> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("running git {}", args.join(" ")))?;
    let mut stdin = child.stdin.take().context("git stdin")?;
    let input = input.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output()?;
    writer
        .join()
        .map_err(|_| anyhow::anyhow!("writing to git panicked"))??;
    ensure!(
        out.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(out.stdout)
}

/// (blob id, path) of every regular file and symlink in the index.
fn index_blobs(root: &Path) -> Result<Vec<(String, String)>> {
    let raw = git(root, &["ls-files", "--stage", "-z"])?;
    let mut out = Vec::new();
    for rec in raw.split(|&b| b == 0).filter(|r| !r.is_empty()) {
        let rec = String::from_utf8_lossy(rec);
        let Some((meta, path)) = rec.split_once('\t') else {
            bail!("unexpected git ls-files line: {rec}");
        };
        let mut parts = meta.split(' ');
        let (Some(mode), Some(id)) = (parts.next(), parts.next()) else {
            bail!("unexpected git ls-files line: {rec}");
        };
        if mode == "160000" {
            continue; // a submodule: a commit, not a blob
        }
        out.push((id.to_string(), path.to_string()));
    }
    Ok(out)
}

/// (blob id, path) of every file a change adds or modifies since `base`.
fn changed_blobs(root: &Path, base: &str) -> Result<Vec<(String, String)>> {
    let diff = |revs: &[&str]| {
        let mut args = vec![
            "diff",
            "--raw",
            "-z",
            "--no-abbrev",
            "--no-renames",
            "--diff-filter=AMT",
        ];
        args.extend_from_slice(revs);
        git(root, &args)
    };
    let range = format!("{base}...HEAD");
    // A shallow clone has no merge base: compare the trees directly.
    let raw = diff(&[&range]).or_else(|_| diff(&[base, "HEAD"]))?;
    let mut out = Vec::new();
    let mut fields = raw.split(|&b| b == 0).filter(|r| !r.is_empty());
    while let Some(meta) = fields.next() {
        let meta = String::from_utf8_lossy(meta);
        let path = fields.next().context("git diff --raw: missing path")?;
        let parts: Vec<&str> = meta.trim_start_matches(':').split(' ').collect();
        ensure!(parts.len() >= 5, "unexpected git diff --raw line: {meta}");
        if parts[1] == "160000" {
            continue;
        }
        out.push((
            parts[3].to_string(),
            String::from_utf8_lossy(path).into_owned(),
        ));
    }
    Ok(out)
}

/// Sizes of blobs by id.
fn sizes(root: &Path, ids: &BTreeSet<&str>) -> Result<BTreeMap<String, u64>> {
    let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
    let raw = git_stdin(
        root,
        &["cat-file", "--batch-check=%(objectname) %(objectsize)"],
        input.as_bytes(),
    )?;
    let mut out = BTreeMap::new();
    for line in String::from_utf8_lossy(&raw).lines() {
        let mut parts = line.split(' ');
        if let (Some(id), Some(size)) = (parts.next(), parts.next())
            && let Ok(size) = size.parse()
        {
            out.insert(id.to_string(), size);
        }
    }
    Ok(out)
}

/// The paths `.gitattributes` (as staged) send to LFS.
fn lfs_paths(root: &Path, paths: &[&str]) -> Result<BTreeSet<String>> {
    let mut input = Vec::new();
    for p in paths {
        input.extend_from_slice(p.as_bytes());
        input.push(0);
    }
    let raw = git_stdin(
        root,
        &["check-attr", "--cached", "-z", "--stdin", "filter"],
        &input,
    )?;
    let fields: Vec<&[u8]> = raw.split(|&b| b == 0).collect();
    Ok(fields
        .chunks(3)
        .filter(|c| c.len() == 3 && c[2] == b"lfs")
        .map(|c| String::from_utf8_lossy(c[0]).into_owned())
        .collect())
}

/// Whether each small blob is an LFS pointer, read in one `git cat-file`.
fn pointers(root: &Path, ids: &BTreeSet<&str>) -> Result<BTreeSet<String>> {
    Ok(contents(root, ids)?
        .into_iter()
        .filter(|(_, bytes)| is_pointer(bytes))
        .map(|(id, _)| id)
        .collect())
}

/// What each blob holds, by id, read in one `git cat-file`.
pub fn contents(root: &Path, ids: &BTreeSet<&str>) -> Result<BTreeMap<String, Vec<u8>>> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
    let raw = git_stdin(root, &["cat-file", "--batch"], input.as_bytes())?;
    let mut out = BTreeMap::new();
    let mut rest = raw.as_slice();
    while let Some(nl) = rest.iter().position(|&b| b == b'\n') {
        let header = String::from_utf8_lossy(&rest[..nl]).into_owned();
        rest = &rest[nl + 1..];
        let mut parts = header.split(' ');
        let (Some(id), Some(_kind), Some(size)) = (parts.next(), parts.next(), parts.next()) else {
            continue; // "<id> missing"
        };
        let size: usize = size.parse().context("git cat-file size")?;
        ensure!(rest.len() > size, "git cat-file --batch: short read");
        out.insert(id.to_string(), rest[..size].to_vec());
        rest = &rest[size + 1..];
    }
    Ok(out)
}

/// Turn (id, path) pairs into tracked files.
fn describe(root: &Path, blobs: &[(String, String)]) -> Result<Vec<Tracked>> {
    let ids: BTreeSet<&str> = blobs.iter().map(|(id, _)| id.as_str()).collect();
    let sizes = sizes(root, &ids)?;
    let paths: Vec<&str> = blobs.iter().map(|(_, p)| p.as_str()).collect();
    let lfs = lfs_paths(root, &paths)?;
    let small: BTreeSet<&str> = blobs
        .iter()
        .filter(|(id, _)| sizes.get(id).is_some_and(|&s| s < POINTER_MAX))
        .map(|(id, _)| id.as_str())
        .collect();
    // Only small blobs can be pointers; read only those that could matter:
    // LFS files, for BIG-002 (other small blobs barely move BIG-003).
    let candidates: BTreeSet<&str> = blobs
        .iter()
        .filter(|(id, p)| small.contains(id.as_str()) && lfs.contains(p))
        .map(|(id, _)| id.as_str())
        .collect();
    let pointers = pointers(root, &candidates)?;
    Ok(blobs
        .iter()
        .map(|(id, path)| Tracked {
            path: path.clone(),
            size: sizes.get(id).copied().unwrap_or(0),
            lfs: lfs.contains(path),
            pointer: pointers.contains(id),
        })
        .collect())
}

fn read_list(root: &Path) -> Result<AllowList> {
    let text =
        std::fs::read_to_string(root.join(LIST)).with_context(|| format!("reading {LIST}"))?;
    toml::from_str(&text).with_context(|| format!("parsing {LIST}"))
}

/// Check the repo at `root`; with `base`, also the change since it.
pub fn check(root: &Path, base: Option<&str>) -> Result<Report> {
    let list = read_list(root)?;
    let tracked = describe(root, &index_blobs(root)?)?;
    let (mut problems, listed) = check_tree(&tracked, &list);
    let mut added_bytes = None;
    if let Some(base) = base {
        let added = describe(root, &changed_blobs(root, base)?)?;
        let (problem, total) = check_change(&added);
        problems.extend(problem);
        added_bytes = Some(total);
    }
    Ok(Report {
        problems,
        listed,
        added_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const OID: &str = "4d7a214614ab2935c943f9e0ff69d22eadbb8f32b1258daaa5e2ca24d17e2393";

    fn pointer(size: u64) -> String {
        format!("version https://git-lfs.github.com/spec/v1\noid sha256:{OID}\nsize {size}\n")
    }

    fn file(path: &str, size: u64, lfs: bool, pointer: bool) -> Tracked {
        Tracked {
            path: path.into(),
            size,
            lfs,
            pointer,
        }
    }

    fn list(entries: &[(&str, &str)]) -> AllowList {
        AllowList {
            file: entries
                .iter()
                .map(|(p, r)| Allowed {
                    path: (*p).into(),
                    reason: (*r).into(),
                })
                .collect(),
        }
    }

    fn rules(problems: &[Problem]) -> Vec<(&str, &str)> {
        problems.iter().map(|p| (p.rule, p.path.as_str())).collect()
    }

    #[test]
    fn pointers_follow_the_spec() {
        assert!(is_pointer(pointer(12345).as_bytes()));
        let ext = format!(
            "version https://git-lfs.github.com/spec/v1\next-0-foo sha256:{OID}\noid sha256:{OID}\nsize 1\n"
        );
        assert!(is_pointer(ext.as_bytes()));
        // No trailing newline, wrong version, bad oid, unsorted, missing size.
        assert!(!is_pointer(pointer(1).trim_end().as_bytes()));
        assert!(!is_pointer(
            pointer(1).replace("spec/v1", "spec/v2").as_bytes()
        ));
        assert!(!is_pointer(pointer(1).replace(OID, "abc").as_bytes()));
        assert!(!is_pointer(
            pointer(1).replace(OID, &OID.to_uppercase()).as_bytes()
        ));
        assert!(!is_pointer(
            format!("version https://git-lfs.github.com/spec/v1\nsize 1\noid sha256:{OID}\n")
                .as_bytes()
        ));
        assert!(!is_pointer(
            format!("version https://git-lfs.github.com/spec/v1\noid sha256:{OID}\n").as_bytes()
        ));
        assert!(!is_pointer(b"\x89PNG\r\n\x1a\n"));
        assert!(!is_pointer(&[b'a'; 2000]));
    }

    #[test]
    fn big_ordinary_blob_fails_with_a_fix() {
        let (p, _) = check_tree(&[file("a/pic.png", 2 << 20, false, false)], &list(&[]));
        assert_eq!(rules(&p), [("BIG-001", "a/pic.png")]);
        assert!(p[0].message.contains("2.0 MiB"), "{}", p[0].message);
        assert!(p[0].message.contains("git lfs track"), "{}", p[0].message);
        assert!(p[0].message.contains("git rm --cached -- 'a/pic.png'"));
    }

    #[test]
    fn just_under_the_limit_passes() {
        let (p, _) = check_tree(&[file("a.csv", FILE_LIMIT - 1, false, false)], &list(&[]));
        assert!(p.is_empty(), "{p:?}");
        let (p, _) = check_tree(&[file("a.csv", FILE_LIMIT, false, false)], &list(&[]));
        assert_eq!(rules(&p), [("BIG-001", "a.csv")]);
    }

    #[test]
    fn lfs_files_must_be_pointers() {
        let files = [
            file("ok.pdf", 130, true, true),
            file("bad.pdf", 300, true, false),
        ];
        let (p, _) = check_tree(&files, &list(&[]));
        assert_eq!(rules(&p), [("BIG-002", "bad.pdf")]);
        assert!(p[0].message.contains("git add --renormalize"));
    }

    #[test]
    fn listed_files_pass_and_stale_entries_fail() {
        let files = [file("fixtures/big.csv", 3 << 20, false, false)];
        let (p, n) = check_tree(
            &files,
            &list(&[("fixtures/big.csv", "test data"), ("gone.bin", "old")]),
        );
        assert_eq!(rules(&p), [("BIG-004", "gone.bin")]);
        assert_eq!(n, 1);
    }

    #[test]
    fn entries_need_a_reason_and_appear_once() {
        let files = [file("x.bin", 3 << 20, false, false)];
        let (p, _) = check_tree(&files, &list(&[("x.bin", " "), ("x.bin", "why")]));
        assert_eq!(rules(&p), [("BIG-004", "x.bin"), ("BIG-004", "x.bin")]);
    }

    #[test]
    fn a_listed_file_that_shrank_is_stale() {
        let files = [file("x.bin", 10, false, false)];
        let (p, _) = check_tree(&files, &list(&[("x.bin", "why")]));
        assert_eq!(rules(&p), [("BIG-004", "x.bin")]);
    }

    #[test]
    fn change_total_counts_ordinary_blobs_only() {
        let added = [
            file("a.png", 6 << 20, false, false),
            file("b.png", 5 << 20, false, false),
            file("c.pdf", 130, true, true),
        ];
        let (p, total) = check_change(&added);
        assert_eq!(total, 11 << 20);
        let p = p.expect("over the limit");
        assert_eq!(p.rule, "BIG-003");
        assert!(
            p.message.starts_with("this change adds 11.0 MiB"),
            "{}",
            p.message
        );
        assert!(p.message.contains("a.png (6.0 MiB), b.png (5.0 MiB)"));
        let (p, total) = check_change(&added[1..]);
        assert!(p.is_none());
        assert_eq!(total, 5 << 20);
    }

    #[test]
    fn human_sizes() {
        assert_eq!(human(5), "5 B");
        assert_eq!(human(2048), "2 KiB");
        assert_eq!(human(1_364_801), "1.3 MiB");
    }

    #[test]
    fn report_renders_ok_and_errors() {
        let ok = Report {
            listed: 1,
            added_bytes: Some(2048),
            ..Report::default()
        };
        assert_eq!(
            render(&ok),
            "big files: ok (1 listed in forge/big-files.toml, change adds 2 KiB of ordinary blobs)\n"
        );
        let bad = Report {
            problems: vec![Problem {
                rule: "BIG-003",
                path: String::new(),
                message: "too much".into(),
            }],
            ..Report::default()
        };
        assert_eq!(render(&bad), "error[BIG-003] too much\n");
    }
    /// The to-do's done-when: a branch adding a 2 MB PNG fails, main passes.
    #[test]
    fn a_real_repo_branch_with_a_png() {
        let dir = tempfile::tempdir().expect("temp dir");
        let root = dir.path();
        let run = |args: &[&str]| {
            git(root, args).expect("git");
        };
        run(&["init", "-q", "-b", "main"]);
        run(&["config", "user.email", "t@example.com"]);
        run(&["config", "user.name", "t"]);
        run(&["config", "commit.gpgsign", "false"]);
        let write = |path: &str, bytes: &[u8]| {
            let full = root.join(path);
            std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
            std::fs::write(full, bytes).expect("write");
        };
        write(
            ".gitattributes",
            b"*.pdf filter=lfs diff=lfs merge=lfs -text\n",
        );
        write("forge/big-files.toml", b"");
        write("small.txt", b"hi\n");
        run(&["add", "-A"]);
        // Stage PDFs as they are, without the LFS clean filter.
        let stage_raw = |path: &str, bytes: &[u8]| {
            write(path, bytes);
            let id = git(root, &["hash-object", "-w", "--no-filters", path]).expect("hash");
            let id = String::from_utf8_lossy(&id).trim().to_string();
            run(&[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("100644,{id},{path}"),
            ]);
        };
        stage_raw("doc.pdf", pointer(5).as_bytes());
        run(&["commit", "-q", "-m", "main"]);
        let main = check(root, None).expect("check main");
        assert!(main.ok(), "{main:?}");

        run(&["checkout", "-q", "-b", "branch"]);
        write("pics/big.png", &vec![7u8; 2_000_000]);
        run(&["add", "-A"]);
        run(&["commit", "-q", "-m", "png"]);
        let branch = check(root, Some("main")).expect("check branch");
        assert_eq!(rules(&branch.problems), [("BIG-001", "pics/big.png")]);
        assert_eq!(branch.added_bytes, Some(2_000_000));
        assert!(render(&branch).contains("git lfs track"));

        // A PDF committed without LFS is BIG-002.
        stage_raw("raw.pdf", b"%PDF-1.7 not a pointer");
        let staged = check(root, None).expect("check index");
        assert_eq!(
            rules(&staged.problems),
            [("BIG-001", "pics/big.png"), ("BIG-002", "raw.pdf")]
        );
    }
}
