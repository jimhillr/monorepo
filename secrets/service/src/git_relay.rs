//! The git smart-HTTP relay's rules (forge decision 0014): which URLs it
//! serves, and which ref updates a push may carry. Pure, so `cargo test`
//! checks it natively; `glue_relay` forwards the bytes.
//!
//! - `/git/monorepo.git/...` serves fetches and clones (`git-upload-pack`)
//!   from whichever forge is healthy.
//! - `/git/push/<branch>.git/...` serves one branch's pushes
//!   (`git-receive-pack`), sent to the forge recorded for that branch. The
//!   branch is in the URL so secret management knows the forge before git asks for
//!   the ref advertisement.

/// Only branches under this prefix can be pushed. No `main`, no tags.
pub const BRANCH_PREFIX: &str = "claude/";

/// The refs/heads form of [`BRANCH_PREFIX`].
pub const REF_PREFIX: &str = "refs/heads/claude/";

/// Largest push body the relay buffers, so it can read the ref commands.
/// Well under the Workers request body limit and the isolate's memory.
pub const MAX_PUSH_BYTES: usize = 48 * 1024 * 1024;

/// Largest command section (the ref updates before the pack) it reads.
pub const MAX_COMMAND_BYTES: usize = 64 * 1024;

/// The git service a request is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    UploadPack,
    ReceivePack,
}

impl Service {
    pub fn name(self) -> &'static str {
        match self {
            Self::UploadPack => "git-upload-pack",
            Self::ReceivePack => "git-receive-pack",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "git-upload-pack" => Some(Self::UploadPack),
            "git-receive-pack" => Some(Self::ReceivePack),
            _ => None,
        }
    }
}

/// One relay request, read from its method, path and query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitRoute {
    /// `GET .../info/refs?service=<service>`.
    Advertise {
        service: Service,
        branch: Option<String>,
    },
    /// `POST .../<service>`.
    Rpc {
        service: Service,
        branch: Option<String>,
    },
}

impl GitRoute {
    pub fn service(&self) -> Service {
        match self {
            Self::Advertise { service, .. } | Self::Rpc { service, .. } => *service,
        }
    }

    pub fn branch(&self) -> Option<&str> {
        match self {
            Self::Advertise { branch, .. } | Self::Rpc { branch, .. } => branch.as_deref(),
        }
    }

    /// The path below the forge's repo URL, such as `/info/refs`.
    pub fn upstream_suffix(&self) -> String {
        match self {
            Self::Advertise { service, .. } => format!("/info/refs?service={}", service.name()),
            Self::Rpc { service, .. } => format!("/{}", service.name()),
        }
    }
}

/// Whether `branch` (without `refs/heads/`) is one an agent may push.
pub fn branch_allowed(branch: &str) -> bool {
    let Some(rest) = branch.strip_prefix(BRANCH_PREFIX) else {
        return false;
    };
    !rest.is_empty()
        && branch.len() <= 200
        && !branch.contains("..")
        && !branch.contains("//")
        && !branch.contains("@{")
        && !branch.ends_with('/')
        && !branch.ends_with(".lock")
        && !branch.ends_with('.')
        && branch
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '_' | '.'))
}

/// Read a relay request. `None` means "not a relay route" or "not allowed".
/// Pushes are only served on a branch URL whose branch an agent may push;
/// fetches on either URL.
pub fn route(method: &str, path: &str, query: Option<&str>) -> Option<GitRoute> {
    let rest = path.strip_prefix("/git/")?;
    let (repo, tail) = rest.split_once(".git/")?;
    let branch = match repo {
        "monorepo" => None,
        _ => {
            let b = repo.strip_prefix("push/")?;
            if !branch_allowed(b) {
                return None;
            }
            Some(b.to_string())
        }
    };
    let route = match (method, tail) {
        ("GET", "info/refs") => {
            let service = query?
                .split('&')
                .find_map(|kv| kv.strip_prefix("service="))
                .and_then(Service::parse)?;
            GitRoute::Advertise { service, branch }
        }
        ("POST", s) => GitRoute::Rpc {
            service: Service::parse(s)?,
            branch,
        },
        _ => return None,
    };
    // Pushes need a branch URL. Fetches work on both: git fetches on the
    // push URL to negotiate what to send (`push.negotiate`).
    match (route.service(), route.branch()) {
        (Service::ReceivePack, None) => None,
        _ => Some(route),
    }
}

/// One ref update at the start of a push.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefUpdate {
    pub old: String,
    pub new: String,
    pub name: String,
}

impl RefUpdate {
    pub fn is_delete(&self) -> bool {
        self.new.bytes().all(|b| b == b'0')
    }
}

/// Read the pkt-line ref commands at the start of a receive-pack body, up
/// to the flush packet. The pack after it isn't read.
pub fn ref_updates(body: &[u8]) -> Result<Vec<RefUpdate>, String> {
    let mut at = 0;
    let mut out = Vec::new();
    loop {
        if at > MAX_COMMAND_BYTES {
            return Err("the ref commands are too long".to_string());
        }
        let head = body
            .get(at..at + 4)
            .ok_or("the push ended before its ref commands did")?;
        let len = std::str::from_utf8(head)
            .ok()
            .and_then(|h| usize::from_str_radix(h, 16).ok())
            .ok_or("the push doesn't start with pkt-lines")?;
        if len == 0 {
            break;
        }
        if len < 4 {
            return Err("unexpected special packet in the ref commands".to_string());
        }
        let line = body
            .get(at + 4..at + len)
            .ok_or("a ref command is cut short")?;
        at += len;
        // A shallow clone names its shallow commits before the commands.
        if line.starts_with(b"shallow ") {
            continue;
        }
        // The first command carries capabilities after a NUL.
        let line = line.split(|b| *b == 0).next().unwrap_or_default();
        let line = std::str::from_utf8(line).map_err(|_| "a ref command isn't UTF-8")?;
        let mut parts = line.trim_end_matches('\n').splitn(3, ' ');
        let (Some(old), Some(new), Some(name)) = (parts.next(), parts.next(), parts.next()) else {
            return Err("a ref command doesn't have old, new and name".to_string());
        };
        let hex =
            |s: &str| (s.len() == 40 || s.len() == 64) && s.bytes().all(|b| b.is_ascii_hexdigit());
        if !hex(old) || !hex(new) {
            return Err("a ref command has a bad object id".to_string());
        }
        out.push(RefUpdate {
            old: old.to_string(),
            new: new.to_string(),
            name: name.to_string(),
        });
    }
    if out.is_empty() {
        return Err("the push updates no refs".to_string());
    }
    Ok(out)
}

/// Git sends a lone flush packet first when a push is bigger than its
/// `http.postBuffer`, to check auth before streaming. It updates nothing,
/// so it is forwarded unchecked and not counted as a write.
pub fn is_probe(body: &[u8]) -> bool {
    body == b"0000"
}

/// Check a push: every ref it updates must be the branch in its URL.
/// Deleting that branch is allowed (it is how threads clean up).
pub fn check_push(branch: &str, body: &[u8]) -> Result<Vec<RefUpdate>, String> {
    if body.len() > MAX_PUSH_BYTES {
        return Err(format!(
            "pushes over {} MB aren't relayed",
            MAX_PUSH_BYTES / 1024 / 1024
        ));
    }
    let updates = ref_updates(body)?;
    let want = format!("refs/heads/{branch}");
    for u in &updates {
        if u.name != want {
            return Err(format!(
                "this URL pushes only {want}, not {}; push each claude/* branch to its own /git/push/<branch>.git",
                u.name
            ));
        }
    }
    Ok(updates)
}

/// What a forge said when it rate limited a relayed git request, kept in
/// the stop record so any session reading `/mint` sees the cause without
/// Worker logs (secrets/issues/relay-github-429-cause.md). The body is
/// cut to one short line; it never holds the token, which only went out
/// in a header.
pub fn rate_limit_detail(status: u16, headers: &[(&str, Option<String>)], body: &str) -> String {
    let mut out = format!("{status} on a relayed git request");
    for (name, value) in headers {
        if let Some(v) = value {
            out.push_str(&format!("; {name} {v}"));
        }
    }
    let line: String = body
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(200)
        .collect();
    if !line.is_empty() {
        out.push_str(&format!("; said \"{line}\""));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_limit_detail_names_headers_and_a_short_body() {
        let d = rate_limit_detail(
            429,
            &[
                ("retry-after", Some("60".into())),
                ("x-github-request-id", None),
            ],
            "Too many\n requests ",
        );
        assert_eq!(
            d,
            "429 on a relayed git request; retry-after 60; said \"Too many requests\""
        );
        let long = "x".repeat(500);
        assert!(rate_limit_detail(429, &[], &long).len() < 260);
    }

    const Z: &str = "0000000000000000000000000000000000000000";
    const A: &str = "1111111111111111111111111111111111111111";

    fn pkt(s: &str) -> Vec<u8> {
        let mut v = format!("{:04x}", s.len() + 4).into_bytes();
        v.extend(s.as_bytes());
        v
    }

    fn push_body(lines: &[String]) -> Vec<u8> {
        let mut b = Vec::new();
        for (i, l) in lines.iter().enumerate() {
            if i == 0 {
                b.extend(pkt(&format!("{l}\0report-status side-band-64k\n")));
            } else {
                b.extend(pkt(&format!("{l}\n")));
            }
        }
        b.extend(b"0000PACK\0\0\0\x02");
        b
    }

    #[test]
    fn only_claude_branches_are_allowed() {
        assert!(branch_allowed("claude/broker-push-relay"));
        assert!(branch_allowed("claude/a/b_c.d"));
        for bad in [
            "main",
            "claude/",
            "claudex/a",
            "claude/../main",
            "claude/a.lock",
            "claude/a b",
            "claude/a//b",
            "claude/a@{1}",
            "release/claude/a",
        ] {
            assert!(!branch_allowed(bad), "{bad}");
        }
    }

    #[test]
    fn routes_fetches_on_the_repo_and_pushes_on_a_branch() {
        assert_eq!(
            route(
                "GET",
                "/git/monorepo.git/info/refs",
                Some("service=git-upload-pack")
            ),
            Some(GitRoute::Advertise {
                service: Service::UploadPack,
                branch: None
            })
        );
        assert_eq!(
            route("POST", "/git/push/claude/x.git/git-receive-pack", None),
            Some(GitRoute::Rpc {
                service: Service::ReceivePack,
                branch: Some("claude/x".into())
            })
        );
        // No pushes on the plain URL, no fetches on a branch URL.
        assert_eq!(
            route("POST", "/git/monorepo.git/git-receive-pack", None),
            None
        );
        assert_eq!(
            route(
                "GET",
                "/git/monorepo.git/info/refs",
                Some("service=git-receive-pack")
            ),
            None
        );
        // Fetches on a push URL are allowed, for push negotiation.
        assert!(route("POST", "/git/push/claude/x.git/git-upload-pack", None).is_some());
        // No branch URL outside claude/*.
        assert_eq!(
            route("POST", "/git/push/main.git/git-receive-pack", None),
            None
        );
        assert_eq!(route("GET", "/git/monorepo.git/HEAD", None), None);
        assert_eq!(
            route(
                "GET",
                "/git/other.git/info/refs",
                Some("service=git-upload-pack")
            ),
            None
        );
    }

    #[test]
    fn upstream_suffix_matches_smart_http() {
        let r = route(
            "GET",
            "/git/push/claude/x.git/info/refs",
            Some("service=git-receive-pack"),
        );
        assert_eq!(
            r.map(|r| r.upstream_suffix()),
            Some("/info/refs?service=git-receive-pack".to_string())
        );
    }

    #[test]
    fn a_push_of_its_own_branch_passes() {
        let body = push_body(&[format!("{Z} {A} refs/heads/claude/x")]);
        let u = check_push("claude/x", &body).unwrap_or_default();
        assert_eq!(u.len(), 1);
        assert!(!u[0].is_delete());
    }

    #[test]
    fn deleting_its_own_branch_passes() {
        let body = push_body(&[format!("{A} {Z} refs/heads/claude/x")]);
        let u = check_push("claude/x", &body).unwrap_or_default();
        assert!(u[0].is_delete());
    }

    #[test]
    fn main_tags_and_other_branches_are_refused() {
        for other in [
            "refs/heads/main",
            "refs/tags/v1",
            "refs/heads/claude/y",
            "refs/heads/claude/x2",
        ] {
            let body = push_body(&[
                format!("{Z} {A} refs/heads/claude/x"),
                format!("{Z} {A} {other}"),
            ]);
            assert!(check_push("claude/x", &body).is_err(), "{other}");
            let body = push_body(&[format!("{Z} {A} {other}")]);
            assert!(check_push("claude/x", &body).is_err(), "{other}");
        }
    }

    #[test]
    fn malformed_pushes_are_refused() {
        assert!(check_push("claude/x", b"").is_err());
        assert!(check_push("claude/x", b"0000").is_err());
        assert!(check_push("claude/x", b"zzzz").is_err());
        assert!(check_push("claude/x", b"00ffshort").is_err());
        assert!(check_push("claude/x", &pkt("abc def refs/heads/claude/x")).is_err());
        // A command section that never flushes, longer than the cap.
        let mut long = Vec::new();
        while long.len() <= MAX_COMMAND_BYTES {
            long.extend(pkt(&format!("{Z} {A} refs/heads/claude/x\n")));
        }
        assert!(check_push("claude/x", &long).is_err());
    }

    #[test]
    fn shallow_lines_before_the_commands_are_skipped() {
        let mut body = pkt("shallow 2f397213d950ac0cf7b41e66c9ec0f3d1ebd115d\n");
        body.extend(push_body(&[format!("{Z} {A} refs/heads/claude/x")]));
        assert_eq!(check_push("claude/x", &body).map(|u| u.len()), Ok(1));
        let mut body = pkt("shallow 2f397213d950ac0cf7b41e66c9ec0f3d1ebd115d\n");
        body.extend(push_body(&[format!("{Z} {A} refs/heads/main")]));
        assert!(check_push("claude/x", &body).is_err());
    }

    #[test]
    fn only_a_lone_flush_is_a_probe() {
        assert!(is_probe(b"0000"));
        assert!(!is_probe(b"00000"));
        assert!(!is_probe(b""));
    }

    #[test]
    fn sha256_object_ids_are_read() {
        let z = "0".repeat(64);
        let a = "a".repeat(64);
        let body = push_body(&[format!("{z} {a} refs/heads/claude/x")]);
        assert!(check_push("claude/x", &body).is_ok());
    }
}
