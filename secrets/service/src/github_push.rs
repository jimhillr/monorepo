//! Pushes to GitHub through its REST Git Data API instead of git smart HTTP
//! (secrets/issues/relay-github-push-off-shared-ips.md). GitHub's git
//! endpoint rate limits Cloudflare's shared egress IPs for traffic that
//! isn't ours (operate/docs/incidents/2026-12-20-github-push-rate-limit.md);
//! the API counts against the App installation's own, documented limits
//! and says why when it stops us.
//!
//! The relay still speaks git to the session: it serves the ref
//! advertisement from the API, reads the pushed pack ([`crate::pack`]),
//! creates each object with one API call in an order where everything an
//! object names already exists, checks GitHub made the very same object
//! IDs (main's SHAs must match on both forges), moves the branch, and
//! answers git with a normal report. Pure, so `cargo test` checks it.

use std::collections::{HashMap, HashSet};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::git_relay::RefUpdate;
use crate::pack::{Id, Kind, Object, hex, object_id, parse_id};

/// Most content-creating API calls one push may make. GitHub allows about
/// 80 a minute and 500 an hour and asks for at least a second between
/// writes; forge decision 0019 budgets 40 a minute and 300 an hour, so
/// every write waits [`PACE_MS`] after the one before, and pushes queue
/// behind each other in the budget object. Text files ride inside
/// their tree's call ([`plan`]), so a push makes far fewer calls than it
/// has objects.
pub const MAX_CALLS: usize = 150;

/// The wait between writes: 40 a minute, one in flight.
pub const PACE_MS: u64 = 1500;

/// Longest a push waits in the write queue before it is refused.
pub const MAX_QUEUE_WAIT_SECS: u64 = 90;

/// A new branch whose pack holds more objects than this goes to GitLab
/// without trying GitHub's API path (its calls can't be counted before the
/// thin pack's bases are read).
pub const MAX_PACK_OBJECTS_API: usize = 2 * MAX_CALLS;

/// Largest file sent inside a tree call; bigger ones get their own call.
pub const MAX_INLINE_BYTES: usize = 512 * 1024;

/// Most file bytes one tree call carries inline.
pub const MAX_INLINE_PER_TREE: usize = 2 * 1024 * 1024;

/// Largest pack the API path takes; bigger ones go to GitLab too.
pub const MAX_PACK_BYTES: usize = 4 * 1024 * 1024;

/// Most delta bases the relay reads back from GitHub for one thin pack.
/// With `no-thin` advertised git sends none; this is for a client that
/// ignores it. (`git push --no-thin` alone is ignored over smart HTTP.)
pub const MAX_BASES: usize = 250;

/// What the relay offers git. No `atomic` or `push-options`: each push is
/// one branch, and options would be dropped. `no-thin` makes git send a
/// pack with every delta's base in it, so the relay reads nothing back from
/// GitHub (checked with git 2.43: `send-pack` then drops `--thin`).
pub const CAPABILITIES: &str =
    "report-status delete-refs side-band-64k quiet ofs-delta no-thin agent=jimhillr-secrets";

pub(crate) const ZERO: &str = "0000000000000000000000000000000000000000";

pub(crate) fn pkt(payload: &[u8]) -> Vec<u8> {
    let mut v = format!("{:04x}", payload.len() + 4).into_bytes();
    v.extend_from_slice(payload);
    v
}

/// The body of `GET info/refs?service=git-receive-pack`, from refs read
/// through the API as `(name, sha)`.
pub fn advertisement(refs: &[(String, String)]) -> Vec<u8> {
    let mut out = pkt(b"# service=git-receive-pack\n");
    out.extend_from_slice(b"0000");
    if refs.is_empty() {
        out.extend(pkt(
            format!("{ZERO} capabilities^{{}}\0{CAPABILITIES}\n").as_bytes()
        ));
    }
    for (i, (name, sha)) in refs.iter().enumerate() {
        let line = if i == 0 {
            format!("{sha} {name}\0{CAPABILITIES}\n")
        } else {
            format!("{sha} {name}\n")
        };
        out.extend(pkt(line.as_bytes()));
    }
    out.extend_from_slice(b"0000");
    out
}

/// A receive-pack body split at its flush: the capabilities the client
/// asked for and the pack after the commands (empty for a delete).
pub fn split_push(body: &[u8]) -> Result<(Vec<String>, &[u8]), String> {
    let mut at = 0;
    let mut caps = Vec::new();
    loop {
        let head = body
            .get(at..at + 4)
            .ok_or("the push ended before its ref commands did")?;
        let len = std::str::from_utf8(head)
            .ok()
            .and_then(|h| usize::from_str_radix(h, 16).ok())
            .ok_or("the push doesn't start with pkt-lines")?;
        if len == 0 {
            at += 4;
            break;
        }
        let line = body
            .get(at + 4..at + len)
            .ok_or("a ref command is cut short")?;
        if caps.is_empty()
            && !line.starts_with(b"shallow ")
            && let Some(nul) = line.iter().position(|b| *b == 0)
        {
            caps = String::from_utf8_lossy(&line[nul + 1..])
                .split_whitespace()
                .map(str::to_string)
                .collect();
        }
        at += len;
    }
    Ok((caps, body.get(at..).unwrap_or_default()))
}

/// Why a push can't take the API path, so the relay sends it to GitLab
/// (a new branch) or refuses it with this reason.
pub fn too_big(pack_len: usize) -> Option<String> {
    (pack_len > MAX_PACK_BYTES).then(|| {
        format!(
            "this push is over {} MB, more than GitHub's API path takes",
            MAX_PACK_BYTES / 1024 / 1024
        )
    })
}

/// The pack's object count, from its header, before reading it all.
pub fn pack_count(pack: &[u8]) -> usize {
    match pack.get(8..12) {
        Some(b) if pack.starts_with(b"PACK") => {
            u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize
        }
        _ => 0,
    }
}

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
    /// The path below `/repos/<owner>/<repo>`.
    pub fn path(&self) -> &'static str {
        match self.kind {
            Kind::Blob => "/git/blobs",
            Kind::Tree => "/git/trees",
            Kind::Commit => "/git/commits",
            Kind::Tag => "/git/tags",
        }
    }
}

/// One tree entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    pub mode: String,
    pub name: Vec<u8>,
    pub id: Id,
}

/// Reads a tree object's entries.
pub fn parse_tree(data: &[u8]) -> Option<Vec<TreeEntry>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < data.len() {
        let sp = data[at..].iter().position(|b| *b == b' ')? + at;
        let nul = data[sp..].iter().position(|b| *b == 0)? + sp;
        let id: Id = data.get(nul + 1..nul + 21)?.try_into().ok()?;
        out.push(TreeEntry {
            mode: String::from_utf8(data[at..sp].to_vec()).ok()?,
            name: data[sp + 1..nul].to_vec(),
            id,
        });
        at = nul + 21;
    }
    Some(out)
}

/// A tree's bytes from GitHub's `GET /git/trees/<sha>` answer, so a thin
/// pack's delta on a tree GitHub has can be applied.
pub fn tree_from_api(v: &Value) -> Result<Vec<u8>, String> {
    if v["truncated"].as_bool() == Some(true) {
        return Err("GitHub cut the tree short".to_string());
    }
    let mut out = Vec::new();
    for e in v["tree"].as_array().ok_or("no tree in GitHub's answer")? {
        let mode = e["mode"].as_str().ok_or("a tree entry has no mode")?;
        let mode = mode.strip_prefix('0').unwrap_or(mode);
        let path = e["path"].as_str().ok_or("a tree entry has no path")?;
        let id = e["sha"]
            .as_str()
            .and_then(parse_id)
            .ok_or("a tree entry has a bad sha")?;
        out.extend_from_slice(mode.as_bytes());
        out.push(b' ');
        out.extend_from_slice(path.as_bytes());
        out.push(0);
        out.extend_from_slice(&id);
    }
    Ok(out)
}

/// A blob's bytes from GitHub's `GET /git/blobs/<sha>` answer.
pub fn blob_from_api(v: &Value) -> Result<Vec<u8>, String> {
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

/// A tree entry's mode as GitHub's API writes it, and its type.
pub(crate) fn api_mode(mode: &str) -> Result<(&'static str, &'static str), String> {
    Ok(match mode {
        "100644" => ("100644", "blob"),
        "100755" => ("100755", "blob"),
        "120000" => ("120000", "blob"),
        "40000" => ("040000", "tree"),
        "160000" => ("160000", "commit"),
        other => {
            return Err(format!(
                "a tree entry has mode {other}, which GitHub's API can't write"
            ));
        }
    })
}

fn tree_body(data: &[u8], inline: &HashMap<Id, &str>) -> Result<Value, String> {
    let entries = parse_tree(data).ok_or("a pushed tree can't be read")?;
    let mut out = Vec::with_capacity(entries.len());
    for e in entries {
        let (mode, kind) = api_mode(&e.mode)?;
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
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

/// A git time (`1734567890 +0100`) as ISO 8601 in the author's own offset,
/// which GitHub keeps in the commit it writes.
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
    let name = &v[..open];
    let email = &v[open + 2..close];
    let mut when = v[close + 2..].split(' ');
    let secs: i64 = when
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or("a commit's time can't be read")?;
    let date = when
        .next()
        .and_then(|tz| iso_time(secs, tz))
        .ok_or("a commit's time zone can't be read")?;
    Ok(json!({ "name": name, "email": email, "date": date }))
}

/// The tree, parents and API body of a commit object. Headers GitHub's API
/// can't write (`encoding`, `mergetag`, ...) are refused, so the commit
/// GitHub makes is byte for byte the one pushed.
pub fn commit_body(data: &[u8]) -> Result<(String, Vec<String>, Value), String> {
    let text = std::str::from_utf8(data).map_err(|_| "a commit isn't UTF-8")?;
    let (head, message) = text.split_once("\n\n").ok_or("a commit has no message")?;
    let mut tree = None;
    let mut parents = Vec::new();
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
    let tree = tree.ok_or("a commit has no tree")?;
    let mut body = json!({
        "message": message,
        "tree": tree,
        "parents": parents,
        "author": author.ok_or("a commit has no author")?,
        "committer": committer.ok_or("a commit has no committer")?,
    });
    if let Some(s) = signature {
        body["signature"] = json!(s);
    }
    Ok((tree, parents, body))
}

/// A blob GitHub makes byte for byte from a tree entry's `content`: UTF-8
/// text with no NUL, not too big.
pub(crate) fn inline_text(o: &Object) -> Option<&str> {
    if o.kind != Kind::Blob || o.data.len() > MAX_INLINE_BYTES || o.data.contains(&0) {
        return None;
    }
    std::str::from_utf8(&o.data).ok()
}

pub(crate) fn blob_step(o: &Object) -> Step {
    Step {
        kind: Kind::Blob,
        sha: hex(&o.id()),
        body: json!({ "content": STANDARD.encode(&o.data), "encoding": "base64" }),
        fallback: Vec::new(),
    }
}

/// The API calls that make `objects` on GitHub, ordered so every object an
/// object names is made first: files that can't ride in a tree, then trees
/// from the leaves up (each carrying its new text files inline, so one call
/// makes them all), then commits from the oldest. Objects named but not
/// pushed are ones GitHub already has (the client was told it has them).
pub fn plan(objects: &[Object]) -> Result<Vec<Step>, String> {
    if let Some(t) = objects.iter().find(|o| o.kind == Kind::Tag) {
        return Err(format!(
            "{} is a tag; only branches are pushed",
            hex(&t.id())
        ));
    }
    let by_id: HashMap<Id, &Object> = objects.iter().map(|o| (o.id(), o)).collect();
    // Trees, children first. Iterative, so a deep tree can't overflow.
    let mut tree_order: Vec<Id> = Vec::new();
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
            for e in parse_tree(&o.data).ok_or("a pushed tree can't be read")? {
                if e.mode == "40000" && !seen.contains(&e.id) {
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
        for e in parse_tree(data).ok_or("a pushed tree can't be read")? {
            if e.mode == "40000" || e.mode == "160000" || placed.contains(&e.id) {
                continue;
            }
            let Some(text) = by_id.get(&e.id).and_then(|o| inline_text(o)) else {
                continue;
            };
            if inline.contains_key(&e.id) {
                continue;
            }
            if bytes + text.len() > MAX_INLINE_PER_TREE {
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
            Vec::new()
        } else {
            let mut f: Vec<Step> = inline
                .keys()
                .filter_map(|b| by_id.get(b).map(|o| blob_step(o)))
                .collect();
            f.push(Step {
                kind: Kind::Tree,
                sha: hex(id),
                body: tree_body(data, &HashMap::new())?,
                fallback: Vec::new(),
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
        .map(|o| commit_body(&o.data).map(|(_, p, b)| (o.id(), (p, b))))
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
                    fallback: Vec::new(),
                });
                continue;
            }
            stack.push((id, true));
            for p in parents.iter().filter_map(|p| parse_id(p)) {
                if !made.contains(&p) {
                    stack.push((p, false));
                }
            }
        }
    }
    if steps.len() > MAX_CALLS {
        return Err(format!(
            "this push needs {} GitHub API calls ({} objects), more than the {MAX_CALLS} one push may make; push fewer commits at a time",
            steps.len(),
            objects.len()
        ));
    }
    Ok(steps)
}

/// The ref call that moves one branch, after its objects exist: create,
/// move (the client already checked fast-forward unless it forced), or
/// delete. `(method, path below the repo, body)`.
pub fn ref_call(u: &RefUpdate) -> (&'static str, String, Option<Value>) {
    let short = u.name.trim_start_matches("refs/");
    if u.is_delete() {
        ("DELETE", format!("/git/refs/{short}"), None)
    } else if u.old.bytes().all(|b| b == b'0') {
        (
            "POST",
            "/git/refs".to_string(),
            Some(json!({ "ref": u.name, "sha": u.new })),
        )
    } else {
        (
            "PATCH",
            format!("/git/refs/{short}"),
            Some(json!({ "sha": u.new, "force": true })),
        )
    }
}

/// Whether the branch is still where the client saw it: `now` is the sha
/// GitHub has (None: no branch). Stops a push racing another.
pub fn still_at(u: &RefUpdate, now: Option<&str>) -> bool {
    match now {
        None => u.old.bytes().all(|b| b == b'0'),
        Some(sha) => sha == u.old,
    }
}

/// Checks a base read back from GitHub is the object asked for.
pub fn check_base(id: &Id, kind: Kind, data: Vec<u8>) -> Option<Object> {
    (object_id(kind, &data) == *id).then_some(Object { kind, data })
}

/// The receive-pack answer git prints: `unpack` and one line per ref,
/// in side band 1 when the client asked for side-band-64k, with
/// `progress` lines on band 2.
pub fn report(
    unpack: Result<(), &str>,
    refs: &[(String, Result<(), String>)],
    progress: &[String],
    sideband: bool,
) -> Vec<u8> {
    let mut inner = Vec::new();
    match unpack {
        Ok(()) => inner.extend(pkt(b"unpack ok\n")),
        Err(why) => inner.extend(pkt(format!("unpack {}\n", one_line(why)).as_bytes())),
    }
    for (name, r) in refs {
        let line = match r {
            Ok(()) => format!("ok {name}\n"),
            Err(why) => format!("ng {name} {}\n", one_line(why)),
        };
        inner.extend(pkt(line.as_bytes()));
    }
    inner.extend_from_slice(b"0000");
    if !sideband {
        return inner;
    }
    let mut out = Vec::new();
    for p in progress {
        let mut band = vec![2u8];
        band.extend_from_slice(format!("relay: {}\n", one_line(p)).as_bytes());
        out.extend(pkt(&band));
    }
    for chunk in inner.chunks(65_000) {
        let mut band = vec![1u8];
        band.extend_from_slice(chunk);
        out.extend(pkt(&band));
    }
    out.extend_from_slice(b"0000");
    out
}

fn one_line(s: &str) -> String {
    s.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(300)
        .collect()
}

#[cfg(test)]
#[expect(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the tests check packs against real git, in a temp repo"
)]
mod tests {
    use super::*;
    use crate::git_relay::ref_updates;
    use crate::pack::{Unpacked, unpack};
    use std::path::Path;
    use std::process::{Command, Stdio};

    #[test]
    fn iso_time_keeps_the_offset() {
        assert_eq!(
            iso_time(0, "+0000").as_deref(),
            Some("1970-01-01T00:00:00+00:00")
        );
        assert_eq!(
            iso_time(1_766_268_000, "-0800").as_deref(),
            Some("2025-12-20T14:00:00-08:00")
        );
        assert_eq!(
            iso_time(1_709_164_800, "+0530").as_deref(),
            Some("2024-02-29T05:30:00+05:30")
        );
        assert_eq!(iso_time(0, "0000"), None);
        assert_eq!(iso_time(0, "+00a0"), None);
    }

    #[test]
    fn advertises_refs_or_capabilities_alone() {
        let empty = advertisement(&[]);
        let text = String::from_utf8_lossy(&empty);
        assert!(text.starts_with("001f# service=git-receive-pack\n0000"));
        assert!(text.contains("capabilities^{}\0report-status"));
        assert!(text.ends_with("0000"));
        let two = advertisement(&[
            ("refs/heads/claude/x".into(), "a".repeat(40)),
            ("refs/heads/main".into(), "b".repeat(40)),
        ]);
        let text = String::from_utf8_lossy(&two);
        assert!(text.contains(&format!(
            "{} refs/heads/claude/x\0report-status",
            "a".repeat(40)
        )));
        assert!(text.contains(&format!("{} refs/heads/main\n", "b".repeat(40))));
    }

    #[test]
    fn report_is_wrapped_in_side_band_one() {
        let r = report(
            Ok(()),
            &[("refs/heads/claude/x".into(), Ok(()))],
            &["made 3 objects".into()],
            true,
        );
        let text = String::from_utf8_lossy(&r);
        assert!(text.contains("\u{2}relay: made 3 objects\n"), "{text:?}");
        assert!(text.contains("\u{1}000eunpack ok\n001bok refs/heads/claude/x\n0000"));
        assert!(text.ends_with("0000"));
        let plain = report(
            Err("bad\npack"),
            &[("refs/heads/claude/x".into(), Err("no".into()))],
            &[],
            false,
        );
        assert_eq!(
            String::from_utf8_lossy(&plain),
            "0014unpack bad pack\n001eng refs/heads/claude/x no\n0000"
        );
    }

    #[test]
    fn ref_calls_create_move_and_delete() {
        let a = "1".repeat(40);
        let b = "2".repeat(40);
        let mk = |old: &str, new: &str| RefUpdate {
            old: old.into(),
            new: new.into(),
            name: "refs/heads/claude/x".into(),
        };
        assert_eq!(ref_call(&mk(ZERO, &a)).0, "POST");
        let (m, p, body) = ref_call(&mk(&a, &b));
        assert_eq!((m, p.as_str()), ("PATCH", "/git/refs/heads/claude/x"));
        assert_eq!(body.unwrap_or_default()["sha"], b);
        assert_eq!(ref_call(&mk(&a, ZERO)).0, "DELETE");
        assert!(still_at(&mk(ZERO, &a), None));
        assert!(!still_at(&mk(ZERO, &a), Some(&b)));
        assert!(still_at(&mk(&a, &b), Some(&a)));
        assert!(!still_at(&mk(&a, &b), None));
    }

    #[test]
    fn tree_round_trips_through_the_api_shape() {
        let mut raw = Vec::new();
        for (mode, name, byte) in [("100644", "a.txt", 1u8), ("40000", "dir", 2u8)] {
            raw.extend_from_slice(format!("{mode} {name}\0").as_bytes());
            raw.extend_from_slice(&[byte; 20]);
        }
        let body = tree_body(&raw, &HashMap::new()).unwrap_or_default();
        assert_eq!(body["tree"][1]["mode"], "040000");
        assert_eq!(body["tree"][1]["type"], "tree");
        let api = json!({ "truncated": false, "tree": body["tree"] });
        assert_eq!(tree_from_api(&api).unwrap_or_default(), raw);
    }

    #[test]
    fn odd_commit_headers_are_refused() {
        let c = b"tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\nauthor A <a@x> 0 +0000\ncommitter A <a@x> 0 +0000\nencoding latin1\n\nm\n";
        assert!(commit_body(c).is_err());
    }

    #[test]
    fn signed_commit_signature_is_joined() {
        let c = b"tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904\nauthor A B <a@x> 10 -0130\ncommitter A <a@x> 0 +0000\ngpgsig -----BEGIN SSH SIGNATURE-----\n abc\n -----END SSH SIGNATURE-----\n\nm\n";
        let (_, _, body) = commit_body(c).unwrap_or_default();
        assert_eq!(
            body["signature"],
            "-----BEGIN SSH SIGNATURE-----\nabc\n-----END SSH SIGNATURE-----"
        );
        assert_eq!(body["author"]["name"], "A B");
        assert_eq!(body["author"]["date"], "1969-12-31T22:30:10-01:30");
        assert_eq!(body["message"], "m\n");
    }

    // ---- Against real git: a pushed pack becomes the same objects. ----
    // These tests start git and write a temp repo: effects on purpose.

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_AUTHOR_NAME", "Relay Test")
            .env("GIT_AUTHOR_EMAIL", "relay@example.com")
            .env("GIT_COMMITTER_NAME", "Relay Test")
            .env("GIT_COMMITTER_EMAIL", "relay@example.com")
            .env("GIT_AUTHOR_DATE", "1766268000 -0800")
            .env("GIT_COMMITTER_DATE", "1766268060 +0100")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn pack_objects(dir: &Path, revs: &str, thin: bool) -> Vec<u8> {
        let mut args = vec!["pack-objects", "--stdout", "--revs", "--delta-base-offset"];
        if thin {
            args.push("--thin");
        }
        let mut child = Command::new("git")
            .args(&args)
            .current_dir(dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap_or_else(|e| panic!("pack-objects: {e}"));
        use std::io::Write;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(revs.as_bytes());
        }
        let out = child.wait_with_output().unwrap_or_else(|e| panic!("{e}"));
        out.stdout
    }

    fn repo() -> tempdir::Dir {
        let d = tempdir::Dir::new();
        git(d.path(), &["init", "-q", "-b", "main"]);
        // A big file, so a small edit to it packs as a delta.
        let big: String = (0..400)
            .map(|i| format!("line {i} of the shared file\n"))
            .collect();
        std::fs::create_dir_all(d.path().join("a/b")).unwrap_or_default();
        std::fs::write(d.path().join("a/b/big.txt"), &big).unwrap_or_default();
        std::fs::write(d.path().join("top.txt"), "top\n").unwrap_or_default();
        git(d.path(), &["add", "-A"]);
        git(d.path(), &["commit", "-q", "-m", "base"]);
        d
    }

    mod tempdir {
        use std::path::{Path, PathBuf};
        pub struct Dir(PathBuf);
        impl Dir {
            pub fn new() -> Self {
                use std::sync::atomic::{AtomicU32, Ordering};
                static N: AtomicU32 = AtomicU32::new(0);
                let p = std::env::temp_dir().join(format!(
                    "relay-push-test-{}-{}",
                    std::process::id(),
                    N.fetch_add(1, Ordering::Relaxed)
                ));
                let _ = std::fs::remove_dir_all(&p);
                std::fs::create_dir_all(&p).unwrap_or_default();
                Self(p)
            }
            pub fn path(&self) -> &Path {
                &self.0
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    fn read_object(dir: &Path, sha: &str) -> Object {
        let kind = git(dir, &["cat-file", "-t", sha]);
        let out = Command::new("git")
            .args(["cat-file", &kind, sha])
            .current_dir(dir)
            .output()
            .unwrap_or_else(|e| panic!("{e}"));
        Object {
            kind: Kind::parse(&kind).unwrap_or(Kind::Blob),
            data: out.stdout,
        }
    }

    #[test]
    fn a_thin_pack_asks_for_its_bases_then_plans_in_order() {
        let d = repo();
        let base = git(d.path(), &["rev-parse", "HEAD"]);
        let big: String = (0..400)
            .map(|i| format!("line {i} of the shared file\n"))
            .collect();
        std::fs::write(
            d.path().join("a/b/big.txt"),
            format!("{big}one more line\n"),
        )
        .unwrap_or_default();
        std::fs::write(d.path().join("a/new.txt"), "new\n").unwrap_or_default();
        git(d.path(), &["add", "-A"]);
        git(d.path(), &["commit", "-q", "-m", "change"]);
        std::fs::write(d.path().join("top.txt"), "top 2\n").unwrap_or_default();
        git(d.path(), &["commit", "-q", "-am", "second\n\nwith a body"]);
        let head = git(d.path(), &["rev-parse", "HEAD"]);
        let pack = pack_objects(d.path(), &format!("{head}\n^{base}\n"), true);
        assert_eq!(pack_count(&pack), 9);

        let mut bases = HashMap::new();
        let first = unpack(&pack, &bases).unwrap_or(Unpacked::Objects(vec![]));
        let Unpacked::NeedBases(need) = first else {
            panic!("a thin pack with a delta on big.txt needs its base: {first:?}");
        };
        for id in need {
            bases.insert(id, read_object(d.path(), &hex(&id)));
        }
        let Ok(Unpacked::Objects(objects)) = unpack(&pack, &bases) else {
            panic!("the pack resolves with its bases");
        };
        // Every object is what git has under that ID.
        for o in &objects {
            assert_eq!(read_object(d.path(), &hex(&o.id())), *o);
        }
        let steps = plan(&objects).unwrap_or_default();
        assert_made_in_order(&objects, &steps);
        // The new and changed text files ride in their trees.
        assert!(steps.iter().all(|s| s.kind != Kind::Blob), "{steps:?}");
        assert_eq!(steps.len(), objects.len() - 3);
        // The commit body carries what makes GitHub's commit the same.
        let last = steps.last().map(|s| s.body.clone()).unwrap_or_default();
        assert_eq!(last["message"], "second\n\nwith a body\n");
        assert_eq!(last["author"]["date"], "2025-12-20T14:00:00-08:00");
        assert_eq!(last["committer"]["date"], "2025-12-20T23:01:00+01:00");
        assert_eq!(steps.last().map(|s| s.sha.clone()), Some(head));
        // Each fallback makes the same tree with every file on its own.
        for s in steps.iter().filter(|s| !s.fallback.is_empty()) {
            assert_eq!(
                s.fallback.last().map(|f| f.sha.clone()),
                Some(s.sha.clone())
            );
            let inlined: HashSet<String> = s.body["tree"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e["content"].as_str())
                .map(|t| hex(&object_id(Kind::Blob, t.as_bytes())))
                .collect();
            let alone: HashSet<String> = s.fallback[..s.fallback.len() - 1]
                .iter()
                .map(|f| f.sha.clone())
                .collect();
            assert_eq!(inlined, alone);
        }
    }

    /// Every pushed object is made, by its own call or inside a tree whose
    /// inline text hashes to it, and nothing before what it names.
    fn assert_made_in_order(objects: &[Object], steps: &[Step]) {
        let mut made: HashSet<String> = HashSet::new();
        for s in steps {
            if s.kind == Kind::Tree {
                for e in s.body["tree"].as_array().into_iter().flatten() {
                    if let Some(text) = e["content"].as_str() {
                        made.insert(hex(&object_id(Kind::Blob, text.as_bytes())));
                    }
                }
            }
            made.insert(s.sha.clone());
        }
        let wanted: HashSet<String> = objects.iter().map(|o| hex(&o.id())).collect();
        for w in &wanted {
            assert!(made.contains(w), "{w} is never made");
        }
        let in_push = wanted;
        let mut made: HashSet<String> = HashSet::new();
        for s in steps {
            let names: Vec<String> = match s.kind {
                Kind::Tree => s.body["tree"]
                    .as_array()
                    .map(|t| {
                        t.iter()
                            .filter_map(|e| e["sha"].as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default(),
                Kind::Commit => {
                    let mut v: Vec<String> = s.body["parents"]
                        .as_array()
                        .map(|p| {
                            p.iter()
                                .filter_map(|x| x.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default();
                    v.extend(s.body["tree"].as_str().map(String::from));
                    v
                }
                _ => vec![],
            };
            for n in names.iter().filter(|n| in_push.contains(*n)) {
                assert!(made.contains(n), "{} made before {n}", s.sha);
            }
            if s.kind == Kind::Tree {
                for e in s.body["tree"].as_array().into_iter().flatten() {
                    if let Some(text) = e["content"].as_str() {
                        made.insert(hex(&object_id(Kind::Blob, text.as_bytes())));
                    }
                }
            }
            made.insert(s.sha.clone());
        }
    }

    #[test]
    fn a_whole_push_body_splits_into_commands_and_pack() {
        let d = repo();
        let head = git(d.path(), &["rev-parse", "HEAD"]);
        let pack = pack_objects(d.path(), &format!("{head}\n"), false);
        let mut body = pkt(format!(
            "{ZERO} {head} refs/heads/claude/x\0report-status side-band-64k\n"
        )
        .as_bytes());
        body.extend_from_slice(b"0000");
        body.extend_from_slice(&pack);
        let (caps, rest) = split_push(&body).unwrap_or_default();
        assert!(caps.contains(&"side-band-64k".to_string()));
        assert_eq!(rest, pack.as_slice());
        assert_eq!(ref_updates(&body).map(|u| u.len()), Ok(1));
        let Ok(Unpacked::Objects(objects)) = unpack(rest, &HashMap::new()) else {
            panic!("a full pack needs no bases");
        };
        assert_eq!(objects.len(), 6);
        let delete = {
            let mut b =
                pkt(format!("{head} {ZERO} refs/heads/claude/x\0report-status\n").as_bytes());
            b.extend_from_slice(b"0000");
            b
        };
        assert_eq!(split_push(&delete).map(|(_, p)| p.len()), Ok(0));
    }

    #[test]
    fn caps_send_big_pushes_elsewhere() {
        assert!(too_big(MAX_PACK_BYTES).is_none());
        assert!(too_big(MAX_PACK_BYTES + 1).is_some());
        // Files no tree names, and binary, so each needs its own call.
        let many: Vec<Object> = (0..=MAX_CALLS)
            .map(|i| Object {
                kind: Kind::Blob,
                data: format!("{i}\0").into_bytes(),
            })
            .collect();
        assert!(plan(&many).is_err());
        assert_eq!(plan(&many[..MAX_CALLS]).map(|s| s.len()), Ok(MAX_CALLS));
    }

    #[test]
    fn checked_bases_must_match_their_id() {
        let id = object_id(Kind::Blob, b"x");
        assert!(check_base(&id, Kind::Blob, b"x".to_vec()).is_some());
        assert!(check_base(&id, Kind::Blob, b"y".to_vec()).is_none());
        assert!(check_base(&id, Kind::Tree, b"x".to_vec()).is_none());
    }
}
