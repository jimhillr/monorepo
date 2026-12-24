//! The gate's GitHub git through the REST API (forge decision 0019, rule 2:
//! no git smart HTTP to github.com from Cloudflare's shared addresses).
//!
//! GitHub's front door rate limited git over HTTPS from Workers on
//! 2026-12-20 with no request ID and no documented rule
//! (operate/docs/incidents/2026-12-20-github-push-rate-limit.md). The API's
//! limits are written down and its answers say why they stop us, so the
//! gate reads and writes GitHub's objects and refs through it:
//!
//! - **History**: `GET /commits?sha=<head>&per_page=100` gives IDs, trees
//!   and parents of up to [`crate::land::WALK_DEPTH`] commits in one call
//!   ([`history`]). Reads go to GitLab first, over git, when it has the head.
//! - **Trees and files** for a tree swap: `GET /git/trees/<sha>`
//!   ([`entries`]) and `GET /git/blobs/<sha>` ([`blob`]).
//! - **Writing**: one call for each new object, in an order where whatever
//!   an object names exists first ([`plan`]), each answer checked to be the
//!   very ID git would give (main's SHAs match on both forges), then main
//!   moves with `PATCH /git/refs/heads/main` without force, so GitHub
//!   itself refuses a main that moved elsewhere ([`ref_outcome`]).
//! - **Shown merged** (`SHOW_MERGED`, decision 0018): the atomic push of
//!   main and the change's branch becomes two ref calls, main first, the
//!   branch only while it is still the approved head.
//! - **Objects GitLab lacks** for a GitHub-only branch: the trees along
//!   changed paths and their new files, read through the API and rebuilt as
//!   git objects ([`tree_diff`], [`tree_object`]); commits only for a
//!   catch-up, from the gate's own commits ([`gate_commit`]).
//! - **Limit answers** ([`limit_wait`]): any 429, or a 403 with no calls
//!   left, a `Retry-After` or "rate limit" in its words, stops the run and
//!   holds leases, as a git 429 did.
//!
//! The pack-to-API planning is the relay's
//! (`secrets/service/src/github_push.rs`, PR 1806), on the merger's object
//! types; both move into one crate with the relay's move to `forge/relay`
//! (forge decision 0015). Pure, so `cargo test` checks it.

use std::collections::{HashMap, HashSet};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::land::{Header, Node, Outcome};
use crate::trees::{DIR, Entry, write_tree};
use crate::wire::{Id, Kind, Object, hex, object_id, parse_id};

/// Most content-making calls one landing or catch-up may make: the gate's
/// budget for a minute (forge decision 0019: 40, half of GitHub's 80).
/// Text files ride inside their tree's call, so a landing of a branch
/// GitHub already has makes a few (its merged trees and the commit).
pub const MAX_CALLS: usize = 40;

/// The wait between writes: one a second, one in flight (rule 5).
pub const PACE_MS: u64 = 1000;

/// Largest file sent inside a tree call; bigger ones get their own call.
pub const MAX_INLINE_BYTES: usize = 512 * 1024;

/// Most file bytes one tree call carries inline.
pub const MAX_INLINE_PER_TREE: usize = 2 * 1024 * 1024;

/// One API call that makes one object, and the ID it must come back with.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub kind: Kind,
    pub sha: String,
    pub body: Value,
    /// For a tree that carries files inline: the calls that make the same
    /// tree with each file made on its own, should GitHub's tree come back
    /// with another ID.
    pub fallback: Vec<Step>,
}

impl Step {
    /// The path below `/repos/<owner>/<repo>/`.
    #[must_use]
    pub fn path(&self) -> &'static str {
        match self.kind {
            Kind::Blob => "git/blobs",
            Kind::Tree => "git/trees",
            Kind::Commit => "git/commits",
            Kind::Tag => "git/tags",
        }
    }
}

fn parse_entries(data: &[u8]) -> Result<Vec<Entry>, String> {
    crate::trees::parse_tree(data).ok_or_else(|| "a tree can't be read".to_string())
}

fn tree_body(data: &[u8], inline: &HashMap<Id, &str>) -> Result<Value, String> {
    let mut out = vec![];
    for e in parse_entries(data)? {
        let (mode, kind) = match e.mode.as_str() {
            "100644" => ("100644", "blob"),
            "100755" => ("100755", "blob"),
            "120000" => ("120000", "blob"),
            DIR => ("040000", "tree"),
            "160000" => ("160000", "commit"),
            other => {
                return Err(format!(
                    "a tree entry has mode {other}, which GitHub's API can't write"
                ));
            }
        };
        let path = String::from_utf8(e.name).map_err(|_| "a file name isn't UTF-8")?;
        match inline.get(&e.id).filter(|_| kind == "blob") {
            Some(text) => {
                out.push(json!({ "path": path, "mode": mode, "type": kind, "content": text }));
            }
            None => {
                out.push(json!({ "path": path, "mode": mode, "type": kind, "sha": hex(&e.id) }));
            }
        }
    }
    Ok(json!({ "tree": out }))
}

/// Days since 1970-01-01 to a civil date (Howard Hinnant's algorithm).
fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = u32::try_from(doy - (153 * mp + 2) / 5 + 1).unwrap_or(1);
    let m = u32::try_from(if mp < 10 { mp + 3 } else { mp - 9 }).unwrap_or(1);
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// A git time (`1734567890 +0100`) as ISO 8601 in the author's own offset,
/// which GitHub keeps in the commit it writes.
#[must_use]
pub fn iso_time(secs: i64, tz: &str) -> Option<String> {
    let b = tz.as_bytes();
    if b.len() != 5 || !matches!(b[0], b'+' | b'-') || !tz[1..].bytes().all(|c| c.is_ascii_digit())
    {
        return None;
    }
    let hh: i64 = tz[1..3].parse().ok()?;
    let mm: i64 = tz[3..5].parse().ok()?;
    let sign = if b[0] == b'-' { -1 } else { 1 };
    let local = secs + sign * (hh * 3600 + mm * 60);
    let (y, mo, d) = civil(local.div_euclid(86_400));
    let s = local.rem_euclid(86_400);
    Some(format!(
        "{y:04}-{mo:02}-{d:02}T{:02}:{:02}:{:02}{}{}:{}",
        s / 3600,
        s % 3600 / 60,
        s % 60,
        &tz[..1],
        &tz[1..3],
        &tz[3..5]
    ))
}

fn person(v: &str) -> Result<Value, String> {
    let open = v.rfind(" <").ok_or("a commit's person has no email")?;
    let close = v.rfind("> ").ok_or("a commit's person has no time")?;
    if close < open {
        return Err("a commit's person can't be read".to_string());
    }
    let mut when = v[close + 2..].split(' ');
    let secs: i64 = when
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or("a commit's time can't be read")?;
    let date = when
        .next()
        .and_then(|tz| iso_time(secs, tz))
        .ok_or("a commit's time zone can't be read")?;
    Ok(json!({ "name": &v[..open], "email": &v[open + 2..close], "date": date }))
}

/// The parents and API body of a commit object. Headers GitHub's API can't
/// write (`encoding`, `mergetag`, ...) are refused, so the commit GitHub
/// makes is byte for byte the one we have.
///
/// # Errors
///
/// A commit the API can't make the same.
pub fn commit_body(data: &[u8]) -> Result<(Vec<String>, Value), String> {
    let text = std::str::from_utf8(data).map_err(|_| "a commit isn't UTF-8")?;
    let (head, message) = text.split_once("\n\n").ok_or("a commit has no message")?;
    let mut tree = None;
    let mut parents = vec![];
    let mut author = None;
    let mut committer = None;
    let mut signature: Option<String> = None;
    let mut in_sig = false;
    for line in head.split('\n') {
        if let Some(cont) = line.strip_prefix(' ') {
            if !in_sig {
                return Err("a commit has a continued header GitHub can't write".to_string());
            }
            if let Some(s) = signature.as_mut() {
                s.push('\n');
                s.push_str(cont);
            }
            continue;
        }
        in_sig = false;
        let (k, v) = line
            .split_once(' ')
            .ok_or("a commit header can't be read")?;
        match k {
            "tree" => tree = Some(v.to_string()),
            "parent" => parents.push(v.to_string()),
            "author" => author = Some(person(v)?),
            "committer" => committer = Some(person(v)?),
            "gpgsig" => {
                signature = Some(v.to_string());
                in_sig = true;
            }
            other => {
                return Err(format!(
                    "a commit has a {other} header, which GitHub's API can't write"
                ));
            }
        }
    }
    let mut body = json!({
        "message": message,
        "tree": tree.ok_or("a commit has no tree")?,
        "parents": parents,
        "author": author.ok_or("a commit has no author")?,
        "committer": committer.ok_or("a commit has no committer")?,
    });
    if let Some(s) = signature {
        body["signature"] = json!(s);
    }
    Ok((parents, body))
}

/// A blob GitHub makes byte for byte from a tree entry's `content`: UTF-8
/// text with no NUL, not too big.
fn inline_text(o: &Object) -> Option<&str> {
    if o.kind != Kind::Blob || o.data.len() > MAX_INLINE_BYTES || o.data.contains(&0) {
        return None;
    }
    std::str::from_utf8(&o.data).ok()
}

fn blob_step(o: &Object) -> Step {
    Step {
        kind: Kind::Blob,
        sha: hex(&o.id()),
        body: json!({ "content": STANDARD.encode(&o.data), "encoding": "base64" }),
        fallback: vec![],
    }
}

/// The API calls that make `objects` on GitHub, ordered so every object an
/// object names is made first: files that can't ride in a tree, then trees
/// from the leaves up (each carrying its new text files inline, so one call
/// makes them all), then commits from the oldest. Objects named but not
/// given are ones GitHub has already.
///
/// # Errors
///
/// A tag, an object the API can't make the same, or more than
/// [`MAX_CALLS`] calls.
pub fn plan(objects: &[Object]) -> Result<Vec<Step>, String> {
    if let Some(t) = objects.iter().find(|o| o.kind == Kind::Tag) {
        return Err(format!("{} is a tag; the gate lands commits", hex(&t.id())));
    }
    let by_id: HashMap<Id, &Object> = objects.iter().map(|o| (o.id(), o)).collect();
    // Trees, children first. Iterative, so a deep tree can't overflow.
    let mut tree_order: Vec<Id> = vec![];
    let mut seen: HashSet<Id> = HashSet::new();
    for root in objects.iter().filter(|o| o.kind == Kind::Tree) {
        let mut stack = vec![(root.id(), false)];
        while let Some((id, expanded)) = stack.pop() {
            if seen.contains(&id) {
                continue;
            }
            let Some(o) = by_id.get(&id).filter(|o| o.kind == Kind::Tree) else {
                continue;
            };
            if expanded {
                seen.insert(id);
                tree_order.push(id);
                continue;
            }
            stack.push((id, true));
            for e in parse_entries(&o.data)? {
                if e.is_dir() && !seen.contains(&e.id) {
                    stack.push((e.id, false));
                }
            }
        }
    }
    // Each new text file rides in the first tree (in that order) naming it.
    let mut placed: HashSet<Id> = HashSet::new();
    let mut inline_by_tree: Vec<HashMap<Id, &str>> = Vec::with_capacity(tree_order.len());
    for id in &tree_order {
        let mut inline: HashMap<Id, &str> = HashMap::new();
        let mut bytes = 0usize;
        let data = by_id.get(id).map(|o| o.data.as_slice()).unwrap_or_default();
        for e in parse_entries(data)? {
            if e.is_dir() || e.mode == "160000" || placed.contains(&e.id) {
                continue;
            }
            let Some(text) = by_id.get(&e.id).and_then(|o| inline_text(o)) else {
                continue;
            };
            if inline.contains_key(&e.id) || bytes + text.len() > MAX_INLINE_PER_TREE {
                continue;
            }
            bytes += text.len();
            inline.insert(e.id, text);
        }
        placed.extend(inline.keys().copied());
        inline_by_tree.push(inline);
    }
    let mut steps: Vec<Step> = objects
        .iter()
        .filter(|o| o.kind == Kind::Blob && !placed.contains(&o.id()))
        .map(blob_step)
        .collect();
    for (id, inline) in tree_order.iter().zip(&inline_by_tree) {
        let data = by_id.get(id).map(|o| o.data.as_slice()).unwrap_or_default();
        let fallback = if inline.is_empty() {
            vec![]
        } else {
            let mut f: Vec<Step> = inline
                .keys()
                .filter_map(|b| by_id.get(b).map(|o| blob_step(o)))
                .collect();
            f.push(Step {
                kind: Kind::Tree,
                sha: hex(id),
                body: tree_body(data, &HashMap::new())?,
                fallback: vec![],
            });
            f
        };
        steps.push(Step {
            kind: Kind::Tree,
            sha: hex(id),
            body: tree_body(data, inline)?,
            fallback,
        });
    }
    // Commits, parents first.
    let mut made: HashSet<Id> = HashSet::new();
    let commits: HashMap<Id, (Vec<String>, Value)> = objects
        .iter()
        .filter(|o| o.kind == Kind::Commit)
        .map(|o| commit_body(&o.data).map(|pb| (o.id(), pb)))
        .collect::<Result<_, _>>()?;
    for root in objects.iter().filter(|o| o.kind == Kind::Commit) {
        let mut stack = vec![(root.id(), false)];
        while let Some((id, expanded)) = stack.pop() {
            if made.contains(&id) {
                continue;
            }
            let Some((parents, body)) = commits.get(&id) else {
                continue;
            };
            if expanded {
                made.insert(id);
                steps.push(Step {
                    kind: Kind::Commit,
                    sha: hex(&id),
                    body: body.clone(),
                    fallback: vec![],
                });
                continue;
            }
            stack.push((id, true));
            for p in parents.iter().filter_map(|p| parse_id(p).ok()) {
                if !made.contains(&p) {
                    stack.push((p, false));
                }
            }
        }
    }
    if steps.len() > MAX_CALLS {
        return Err(format!(
            "GitHub needs {} API calls for {} objects, more than the {MAX_CALLS} one landing may make (forge decision 0019)",
            steps.len(),
            objects.len()
        ));
    }
    Ok(steps)
}

/// What a create call's answer says about its object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Made {
    /// GitHub made the object with the expected ID.
    Same,
    /// GitHub made another ID: the bytes differ from ours.
    Other(String),
    /// GitHub lacks an object this one names (422): send what it lacks.
    Missing(String),
    /// GitHub declined it by its own rules (403 or 409: a ruleset, or a
    /// permission such as `workflows`): it will decline it again.
    Refused(String),
    /// Anything else, with GitHub's words.
    Failed(String),
}

/// Reads the answer to one create call for `sha`.
#[must_use]
pub fn made(status: u16, v: &Value, sha: &str) -> Made {
    match status {
        200 | 201 => match v["sha"].as_str() {
            Some(got) if got == sha => Made::Same,
            Some(got) => Made::Other(got.to_string()),
            None => Made::Failed("GitHub's answer has no sha".into()),
        },
        422 => Made::Missing(message(v)),
        403 | 409 => Made::Refused(format!("HTTP {status}: {}", message(v))),
        _ => Made::Failed(format!("HTTP {status}: {}", message(v))),
    }
}

/// GitHub's `message` (and the first error's), or the body cut short.
#[must_use]
pub fn message(v: &Value) -> String {
    let mut m = match v["message"].as_str() {
        Some(s) => s.to_string(),
        None => v.to_string().chars().take(200).collect(),
    };
    if let Some(e) = v["errors"].as_array().and_then(|a| a.first()) {
        let detail = e
            .as_str()
            .map(str::to_string)
            .or_else(|| e["message"].as_str().map(str::to_string))
            .unwrap_or_else(|| e.to_string());
        m = format!("{m}: {detail}");
    }
    m.chars().take(300).collect()
}

/// Reads the answer to `PATCH /git/refs/heads/main` (no force) moving main
/// to `new`.
#[must_use]
pub fn ref_outcome(status: u16, v: &Value, new: &str) -> Outcome {
    let why = message(v);
    let lower = why.to_ascii_lowercase();
    match status {
        200 | 201 => match v["object"]["sha"].as_str() {
            Some(s) if s == new => Outcome::Landed,
            Some(s) => Outcome::Failed(format!("GitHub moved main to {s}, not {new}")),
            None => Outcome::Failed("GitHub's ref answer has no sha".into()),
        },
        422 if lower.contains("fast forward") || lower.contains("fast-forward") => {
            Outcome::Diverged(why)
        }
        422 if lower.contains("does not exist") || lower.contains("not a valid") => {
            Outcome::Missing(why)
        }
        // A ruleset, a protected branch or a missing permission (such as
        // `workflows` for a change under .github/workflows): GitHub will
        // decline it again.
        403 | 409 | 422 => Outcome::Refused(format!("HTTP {status}: {why}")),
        _ => Outcome::Failed(format!("HTTP {status}: {why}")),
    }
}

/// Whether a GitHub answer is a limit answer (forge decision 0019, rule 3)
/// and, if so, how many seconds it asks us to wait: `Retry-After`, else
/// until `x-ratelimit-reset` when no calls are left, else `None` (the
/// coordinator's default wait). `Some(None)` is a limit answer that named
/// no wait.
#[must_use]
pub fn limit_wait(
    status: u16,
    retry_after: Option<&str>,
    remaining: Option<&str>,
    reset: Option<&str>,
    body: &str,
    now_s: i64,
) -> Option<Option<i64>> {
    let out = remaining.map(str::trim) == Some("0");
    let said = body.to_ascii_lowercase().contains("rate limit");
    let limited = status == 429 || (status == 403 && (out || retry_after.is_some() || said));
    if !limited {
        return None;
    }
    if let Some(s) = retry_after.and_then(|s| s.trim().parse::<i64>().ok()) {
        return Some(Some(s));
    }
    if out && let Some(r) = reset.and_then(|s| s.trim().parse::<i64>().ok()) {
        return Some(Some((r - now_s).max(1)));
    }
    Some(None)
}

/// The commits in a `GET /commits?sha=...` answer, newest first.
///
/// # Errors
///
/// An answer that isn't a commit list.
pub fn history(v: &Value) -> Result<Vec<Node>, String> {
    let list = v.as_array().ok_or("GitHub's commit list isn't a list")?;
    list.iter()
        .map(|c| {
            let id = c["sha"].as_str().ok_or("a listed commit has no sha")?;
            let tree = c["commit"]["tree"]["sha"]
                .as_str()
                .ok_or("a listed commit has no tree")?;
            let parents = c["parents"]
                .as_array()
                .ok_or("a listed commit has no parents")?
                .iter()
                .map(|p| p["sha"].as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()
                .ok_or("a listed commit's parent has no sha")?;
            Ok(Node {
                id: id.to_string(),
                header: Header {
                    tree: tree.to_string(),
                    parents,
                },
            })
        })
        .collect()
}

/// A tree's entries from GitHub's `GET /git/trees/<sha>` answer.
///
/// # Errors
///
/// A cut-short or unreadable tree.
pub fn entries(v: &Value) -> Result<Vec<Entry>, String> {
    if v["truncated"].as_bool() == Some(true) {
        return Err("GitHub cut the tree short".to_string());
    }
    v["tree"]
        .as_array()
        .ok_or("no tree in GitHub's answer")?
        .iter()
        .map(|e| {
            let mode = e["mode"].as_str().ok_or("a tree entry has no mode")?;
            let path = e["path"].as_str().ok_or("a tree entry has no path")?;
            let id = e["sha"]
                .as_str()
                .and_then(|s| parse_id(s).ok())
                .ok_or("a tree entry has a bad sha")?;
            Ok(Entry {
                mode: mode.strip_prefix('0').unwrap_or(mode).to_string(),
                name: path.as_bytes().to_vec(),
                id,
            })
        })
        .collect()
}

/// The files in GitHub's `GET /git/trees/<sha>` answer that are the size of
/// a Git LFS pointer (`crate::lfs::pointer_sized`), by ID.
#[must_use]
pub fn pointer_sized(v: &Value) -> HashSet<Id> {
    v["tree"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| e["size"].as_u64().is_some_and(crate::lfs::pointer_sized))
        .filter_map(|e| parse_id(e["sha"].as_str()?).ok())
        .collect()
}

/// The git object for tree `id` from its entries, checked to hash to `id`.
///
/// # Errors
///
/// Entries that don't make that tree.
pub fn tree_object(id: &Id, entries: &[Entry]) -> Result<Object, String> {
    let o = write_tree(entries);
    if o.id() == *id {
        Ok(o)
    } else {
        Err(format!(
            "GitHub's tree {} rebuilt as {}",
            hex(id),
            hex(&o.id())
        ))
    }
}

/// A blob's bytes from GitHub's `GET /git/blobs/<sha>` answer.
///
/// # Errors
///
/// An answer that isn't base64 content.
pub fn blob(v: &Value) -> Result<Vec<u8>, String> {
    if v["encoding"].as_str() != Some("base64") {
        return Err("GitHub's blob isn't base64".to_string());
    }
    let text: String = v["content"]
        .as_str()
        .ok_or("no content in GitHub's blob")?
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    STANDARD
        .decode(text)
        .map_err(|_| "GitHub's blob isn't valid base64".to_string())
}

/// The git object for blob `id` from GitHub's answer, checked.
///
/// # Errors
///
/// An unreadable answer, or bytes that aren't that blob.
pub fn blob_object(id: &Id, v: &Value) -> Result<Object, String> {
    let data = blob(v)?;
    if object_id(Kind::Blob, &data) == *id {
        Ok(Object {
            kind: Kind::Blob,
            data,
        })
    } else {
        Err(format!("GitHub's blob {} isn't that file", hex(id)))
    }
}

/// What a tree has that `old` (the same directory elsewhere, if any) lacks:
/// subtrees to walk, each with the old one of its name, and files to read.
/// Submodules are skipped: their commits live in other repositories.
#[must_use]
pub fn tree_diff(new: &[Entry], old: &[Entry]) -> (Vec<(Id, Option<Id>)>, Vec<Id>) {
    let by_name: HashMap<&[u8], &Entry> = old.iter().map(|e| (e.name.as_slice(), e)).collect();
    let mut trees = vec![];
    let mut blobs = vec![];
    for e in new {
        let was = by_name.get(e.name.as_slice());
        if was.is_some_and(|w| w.id == e.id) {
            continue;
        }
        if e.is_dir() {
            trees.push((e.id, was.filter(|w| w.is_dir()).map(|w| w.id)));
        } else if e.mode != "160000" {
            blobs.push(e.id);
        }
    }
    (trees, blobs)
}

/// The files among `wanted` to read from GitHub, each once, leaving out
/// the ones in `local`: files the gate made itself, such as one whose lines
/// it merged, which GitHub doesn't have until the landing makes them.
/// 2026-12-22: asking GitHub for those ("GitHub has no file") held every
/// change whose landing merged a file's lines.
#[must_use]
pub fn files_to_read(wanted: &[Id], local: &[Object]) -> Vec<Id> {
    let made: HashSet<Id> = local
        .iter()
        .filter(|o| o.kind == Kind::Blob)
        .map(Object::id)
        .collect();
    let mut seen: HashSet<Id> = HashSet::new();
    wanted
        .iter()
        .copied()
        .filter(|b| !made.contains(b) && seen.insert(*b))
        .collect()
}

/// The commit `c` from GitHub's commit list, rebuilt as git bytes. Only the
/// gate's own commits can be (one parent or more, signed or not, author and
/// committer times in UTC, as every landing writes them): GitHub's answer
/// gives times in UTC and drops the offset. The ID is checked, with and
/// without a final newline on the message, which GitHub's answer can drop.
///
/// # Errors
///
/// Any commit that doesn't rebuild to its own ID.
pub fn gate_commit(c: &Value) -> Result<Object, String> {
    let sha = c["sha"].as_str().ok_or("a listed commit has no sha")?;
    let id = parse_id(sha).map_err(|e| e.to_string())?;
    let node = history(&json!([c]))?
        .pop()
        .ok_or("a listed commit can't be read")?;
    let person = |p: &Value| -> Result<forge_commit::Person, String> {
        Ok(forge_commit::Person {
            name: p["name"].as_str().ok_or("no name")?.to_string(),
            email: p["email"].as_str().ok_or("no email")?.to_string(),
            when: forge_commit::parse_date(p["date"].as_str().ok_or("no date")?)
                .map_err(|e| e.to_string())?,
        })
    };
    let author = person(&c["commit"]["author"])?;
    let committer = person(&c["commit"]["committer"])?;
    let message = c["commit"]["message"].as_str().ok_or("no message")?;
    for m in [message.to_string(), format!("{message}\n")] {
        let commit = forge_commit::Commit {
            tree: node.header.tree.clone(),
            parents: node.header.parents.clone(),
            author: author.clone(),
            committer: committer.clone(),
            message: m,
        };
        let mut data = forge_commit::commit_bytes(&commit).map_err(|e| e.to_string())?;
        if let Some(s) = c["commit"]["verification"]["signature"].as_str() {
            data = forge_commit::with_signature(&data, s).ok_or("a commit has no message")?;
        }
        let o = Object {
            kind: Kind::Commit,
            data,
        };
        if o.id() == id {
            return Ok(o);
        }
    }
    Err(format!(
        "commit {sha} on GitHub isn't one the gate wrote (or not in UTC), so it can't be copied to another forge through GitHub's API"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::land::Outcome;

    fn blob_obj(text: &str) -> Object {
        Object {
            kind: Kind::Blob,
            data: text.as_bytes().to_vec(),
        }
    }

    #[test]
    fn only_files_the_size_of_an_lfs_pointer_are_worth_reading() {
        let file = |n: u8, size: u64| json!({"mode": "100644", "path": n.to_string(), "sha": hex(&[n; 20]), "size": size});
        let dir = json!({"mode": "040000", "path": "d", "sha": hex(&[9; 20])});
        let tree = json!({"tree": [file(1, 130), file(2, 12), file(3, 1024), dir]});
        assert_eq!(pointer_sized(&tree), HashSet::from([[1; 20]]));
    }

    #[test]
    fn files_the_gate_merged_are_not_read_from_github() {
        let merged = blob_obj("merged lines\n");
        let on_github = blob_obj("from the branch\n");
        let tree = Object {
            kind: Kind::Tree,
            data: vec![],
        };
        let wanted = [on_github.id(), merged.id(), on_github.id()];
        let read = files_to_read(&wanted, &[merged.clone(), tree]);
        assert_eq!(read, vec![on_github.id()]);
        assert!(files_to_read(&[merged.id()], &[merged]).is_empty());
    }

    fn entry(mode: &str, name: &str, id: Id) -> Entry {
        Entry {
            mode: mode.into(),
            name: name.as_bytes().to_vec(),
            id,
        }
    }

    fn commit_obj(tree: &Object, parents: &[&Object], n: u32) -> Object {
        let parents: String = parents
            .iter()
            .map(|p| format!("parent {}\n", hex(&p.id())))
            .collect();
        Object {
            kind: Kind::Commit,
            data: format!(
                "tree {}\n{parents}author A <a@b> {n} +0000\ncommitter G <g@b> {n} -0500\n\nc{n}\n",
                hex(&tree.id())
            )
            .into_bytes(),
        }
    }

    #[test]
    fn plans_files_inline_then_trees_up_then_commits() {
        let text = blob_obj("hello\n");
        let binary = Object {
            kind: Kind::Blob,
            data: vec![0, 1, 2],
        };
        let sub = write_tree(&[entry("100644", "a.txt", text.id())]);
        let root = write_tree(&[
            entry(DIR, "sub", sub.id()),
            entry("100644", "b.bin", binary.id()),
        ]);
        let c1 = commit_obj(&root, &[], 1);
        let c2 = commit_obj(&root, &[&c1], 2);
        let steps = plan(&[
            c2.clone(),
            root.clone(),
            text,
            binary.clone(),
            sub.clone(),
            c1.clone(),
        ])
        .unwrap();
        let order: Vec<(Kind, String)> = steps.iter().map(|s| (s.kind, s.sha.clone())).collect();
        assert_eq!(
            order,
            vec![
                (Kind::Blob, hex(&binary.id())),
                (Kind::Tree, hex(&sub.id())),
                (Kind::Tree, hex(&root.id())),
                (Kind::Commit, hex(&c1.id())),
                (Kind::Commit, hex(&c2.id())),
            ]
        );
        // The text file rides in its tree; the binary one is named by sha.
        assert_eq!(steps[1].body["tree"][0]["content"], "hello\n");
        assert_eq!(steps[2].body["tree"][0]["sha"], hex(&binary.id()));
        assert_eq!(steps[2].body["tree"][1]["mode"], "040000");
        assert_eq!(steps[1].fallback.len(), 2);
        assert_eq!(steps[3].path(), "git/commits");
        // A commit's time keeps its offset.
        assert_eq!(
            steps[3].body["committer"]["date"],
            "1969-12-31T19:00:01-05:00"
        );
    }

    #[test]
    fn too_many_calls_is_refused() {
        let blobs: Vec<Object> = (0..=MAX_CALLS)
            .map(|i| Object {
                kind: Kind::Blob,
                data: vec![0, u8::try_from(i).unwrap()],
            })
            .collect();
        assert!(plan(&blobs).unwrap_err().contains("more than the 40"));
        let tag = Object {
            kind: Kind::Tag,
            data: b"x".to_vec(),
        };
        assert!(plan(&[tag]).is_err());
    }

    #[test]
    fn signed_commits_keep_their_signature_and_odd_headers_are_refused() {
        let signed = b"tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\nauthor A <a@b> 1 +0000\ncommitter A <a@b> 1 +0000\ngpgsig -----BEGIN-----\n line\n -----END-----\n\nmsg\n";
        let (_, body) = commit_body(signed).unwrap();
        assert_eq!(body["signature"], "-----BEGIN-----\nline\n-----END-----");
        assert_eq!(body["message"], "msg\n");
        let odd = b"tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\nencoding latin1\nauthor A <a@b> 1 +0000\ncommitter A <a@b> 1 +0000\n\nmsg\n";
        assert!(commit_body(odd).is_err());
    }

    #[test]
    fn reads_create_answers() {
        let sha = "a".repeat(40);
        assert_eq!(made(201, &json!({ "sha": sha }), &sha), Made::Same);
        assert_eq!(
            made(201, &json!({ "sha": "b".repeat(40) }), &sha),
            Made::Other("b".repeat(40))
        );
        assert!(matches!(
            made(422, &json!({ "message": "Tree SHA does not exist" }), &sha),
            Made::Missing(_)
        ));
        assert!(matches!(made(403, &json!({}), &sha), Made::Refused(_)));
        assert!(matches!(made(500, &json!({}), &sha), Made::Failed(_)));
    }

    #[test]
    fn reads_ref_answers() {
        let new = "c".repeat(40);
        assert_eq!(
            ref_outcome(200, &json!({ "object": { "sha": new } }), &new),
            Outcome::Landed
        );
        assert!(matches!(
            ref_outcome(
                422,
                &json!({ "message": "Update is not a fast forward" }),
                &new
            ),
            Outcome::Diverged(_)
        ));
        assert!(matches!(
            ref_outcome(422, &json!({ "message": "Object does not exist" }), &new),
            Outcome::Missing(_)
        ));
        assert!(matches!(
            ref_outcome(
                422,
                &json!({ "message": "Repository rule violations found", "errors": ["Changes must be made through a pull request."] }),
                &new
            ),
            Outcome::Refused(w) if w.contains("pull request")
        ));
        assert!(matches!(
            ref_outcome(403, &json!({}), &new),
            Outcome::Refused(_)
        ));
        assert!(matches!(
            ref_outcome(502, &json!({}), &new),
            Outcome::Failed(_)
        ));
    }

    #[test]
    fn knows_a_limit_answer() {
        assert_eq!(
            limit_wait(429, Some("120"), None, None, "", 0),
            Some(Some(120))
        );
        assert_eq!(limit_wait(429, None, None, None, "", 0), Some(None));
        assert_eq!(
            limit_wait(403, None, Some("0"), Some("1000"), "", 400),
            Some(Some(600))
        );
        assert_eq!(
            limit_wait(
                403,
                None,
                Some("10"),
                None,
                "You have exceeded a secondary rate limit",
                0
            ),
            Some(None)
        );
        assert_eq!(
            limit_wait(403, Some("60"), None, None, "", 0),
            Some(Some(60))
        );
        // A plain refusal is not a limit.
        assert_eq!(
            limit_wait(403, None, Some("10"), None, "Resource not accessible", 0),
            None
        );
        assert_eq!(limit_wait(200, None, Some("0"), None, "", 0), None);
    }

    #[test]
    fn reads_history_trees_and_blobs() {
        let v = json!([
            { "sha": "a".repeat(40), "commit": { "tree": { "sha": "t".repeat(40) } },
              "parents": [{ "sha": "b".repeat(40) }] },
            { "sha": "b".repeat(40), "commit": { "tree": { "sha": "u".repeat(40) } }, "parents": [] }
        ]);
        let h = history(&v).unwrap();
        assert_eq!(h[0].header.parents, vec!["b".repeat(40)]);
        assert!(h[1].header.parents.is_empty());
        assert!(history(&json!({ "message": "Not Found" })).is_err());

        let text = blob_obj("hi\n");
        let sub = write_tree(&[entry("100755", "run", text.id())]);
        let root = write_tree(&[entry("100644", "z", text.id()), entry(DIR, "a", sub.id())]);
        let answer = json!({ "sha": hex(&root.id()), "truncated": false, "tree": [
            { "path": "a", "mode": "040000", "type": "tree", "sha": hex(&sub.id()) },
            { "path": "z", "mode": "100644", "type": "blob", "sha": hex(&text.id()) }
        ]});
        let es = entries(&answer).unwrap();
        assert_eq!(tree_object(&root.id(), &es).unwrap(), root);
        assert!(tree_object(&sub.id(), &es).is_err());
        assert!(entries(&json!({ "truncated": true, "tree": [] })).is_err());

        let b = json!({ "encoding": "base64", "content": "aGkK\n" });
        assert_eq!(blob_object(&text.id(), &b).unwrap(), text);
        assert!(blob_object(&sub.id(), &b).is_err());
    }

    #[test]
    fn diffs_trees_by_name() {
        let a = blob_obj("a").id();
        let b = blob_obj("b").id();
        let t1 = write_tree(&[entry("100644", "x", a)]).id();
        let t2 = write_tree(&[entry("100644", "x", b)]).id();
        let old = [
            entry("100644", "same", a),
            entry(DIR, "d", t1),
            entry("100644", "f", a),
        ];
        let new = [
            entry("100644", "same", a),
            entry(DIR, "d", t2),
            entry(DIR, "fresh", t1),
            entry("100644", "f", b),
            entry("160000", "sub", b),
        ];
        let (trees, blobs) = tree_diff(&new, &old);
        assert_eq!(trees, vec![(t2, Some(t1)), (t1, None)]);
        assert_eq!(blobs, vec![b]);
    }

    #[test]
    fn rebuilds_the_gates_commits_from_githubs_list() {
        let lease_commit = forge_commit::Commit {
            tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904".into(),
            parents: vec!["d6df0a28abea92f8469aa84f43f649386d678d67".into()],
            author: forge_commit::Person {
                name: "Claude".into(),
                email: "noreply@anthropic.com".into(),
                when: forge_commit::parse_date("2026-12-21T01:00:00Z").unwrap(),
            },
            committer: forge_commit::Person {
                name: "jimhillr-gate".into(),
                email: "gate@jimhillr.com".into(),
                when: forge_commit::parse_date("2026-12-21T01:00:00Z").unwrap(),
            },
            message: "forge: a change (#1)\n\nApproved-by: Jim\n".into(),
        };
        let data = forge_commit::commit_bytes(&lease_commit).unwrap();
        let o = Object {
            kind: Kind::Commit,
            data,
        };
        let listed = |message: &str| {
            json!({
                "sha": hex(&o.id()),
                "commit": {
                    "tree": { "sha": lease_commit.tree },
                    "author": { "name": "Claude", "email": "noreply@anthropic.com", "date": "2026-12-21T01:00:00Z" },
                    "committer": { "name": "jimhillr-gate", "email": "gate@jimhillr.com", "date": "2026-12-21T01:00:00Z" },
                    "message": message
                },
                "parents": [{ "sha": lease_commit.parents[0] }]
            })
        };
        // GitHub's answer drops the final newline; either way it rebuilds.
        assert_eq!(
            gate_commit(&listed("forge: a change (#1)\n\nApproved-by: Jim")).unwrap(),
            o
        );
        assert_eq!(
            gate_commit(&listed("forge: a change (#1)\n\nApproved-by: Jim\n")).unwrap(),
            o
        );
        assert!(gate_commit(&listed("something else")).is_err());
        // A signed one rebuilds with the signature GitHub lists.
        let key = forge_commit::sign::Signer::from_seed(&[7; 32]);
        let signed = Object {
            kind: Kind::Commit,
            data: key.sign_commit(&o.data).unwrap(),
        };
        let mut c = listed("forge: a change (#1)\n\nApproved-by: Jim");
        c["sha"] = json!(hex(&signed.id()));
        assert!(gate_commit(&c).is_err());
        c["commit"]["verification"] = json!({ "signature": key.signature(&o.data) });
        assert_eq!(gate_commit(&c).unwrap(), signed);
    }

    #[test]
    fn writes_git_times_in_their_own_offset() {
        assert_eq!(
            iso_time(0, "+0000").as_deref(),
            Some("1970-01-01T00:00:00+00:00")
        );
        assert_eq!(
            iso_time(1_734_567_890, "+0530").as_deref(),
            Some("2024-12-19T05:54:50+05:30")
        );
        assert_eq!(iso_time(1, "bad"), None);
    }
}
