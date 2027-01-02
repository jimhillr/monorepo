//! A project's built bundle, handed over once for each commit on `main`
//! (forge issue deploys-2): `PUT /bundles/<commit>/<project>`, a `.tar.gz`
//! with its SHA-256 in a header. Push Main's `hand-over` job sends it with
//! its GitHub identity token, so no key for it exists anywhere.

use events_envelope::CommitId;
use forge_oidc::{Job, Pin};

use crate::name::TargetName;

/// Who the job's token must be for.
pub const AUDIENCE: &str = "jimhillr-deploy";

/// The header with the bundle's SHA-256, in hex.
pub const SHA_HEADER: &str = "x-bundle-sha256";

/// The largest bundle taken in. Cloudflare refuses a request over 100 MB on
/// the Free plan; this answers with a reason a little before that.
pub const MAX_BYTES: u64 = 95 * 1000 * 1000;

const REPO: &str = "jimhillr/monorepo";
const WORKFLOW: &str = "jimhillr/monorepo/.github/workflows/push-main.yml@refs/heads/main";

/// The only job that may hand over a bundle: one in push-main.yml as `main`
/// has it, started by a push to `main`.
#[must_use]
pub fn pin() -> Pin {
    Pin::github(vec![
        ("repository", REPO.into()),
        ("ref", "refs/heads/main".into()),
        ("event_name", "push".into()),
        ("job_workflow_ref", WORKFLOW.into()),
    ])
}

/// Which bundle this is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundle {
    pub commit: String,
    pub project: TargetName,
    pub sha256: [u8; 32],
}

/// Why a bundle is refused, before its body is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The path, the hash or the length isn't one.
    Unreadable(&'static str),
    TooLarge,
    /// The token is another commit's.
    OtherCommit,
}

fn sha256(hex: &str) -> Option<[u8; 32]> {
    let good = hex.len() == 64
        && hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let mut bytes = [0; 32];
    for (at, byte) in bytes.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(at * 2..at * 2 + 2)?, 16).ok()?;
    }
    good.then_some(bytes)
}

/// Whether `path` is a bundle's.
#[must_use]
pub fn is_path(path: &str) -> bool {
    path.starts_with("/bundles/")
}

/// Reads a hand-over's path and headers.
///
/// # Errors
///
/// When one of them isn't what it should be, or the bundle is too large.
pub fn read(path: &str, sha: Option<&str>, length: Option<&str>) -> Result<Bundle, Refused> {
    let (commit, project) = path
        .strip_prefix("/bundles/")
        .and_then(|rest| rest.split_once('/'))
        .ok_or(Refused::Unreadable(
            "the path is /bundles/<commit>/<project>",
        ))?;
    CommitId::parse(commit).map_err(|_| Refused::Unreadable("not a commit ID"))?;
    let folders = project.split('/').all(|folder| !folder.is_empty());
    let project = TargetName::try_from(project.to_owned())
        .ok()
        .filter(|_| folders)
        .ok_or(Refused::Unreadable("not a project"))?;
    let sha256 = sha
        .and_then(sha256)
        .ok_or(Refused::Unreadable("x-bundle-sha256 is not a SHA-256"))?;
    let length = length.and_then(|text| text.parse::<u64>().ok());
    match length {
        None | Some(0) => Err(Refused::Unreadable("the bundle's length is missing")),
        Some(length) if length > MAX_BYTES => Err(Refused::TooLarge),
        Some(_) => Ok(Bundle {
            commit: commit.to_owned(),
            project,
            sha256,
        }),
    }
}

impl Bundle {
    /// Where it is kept.
    #[must_use]
    pub fn key(&self) -> String {
        format!("{}/{}.tar.gz", self.project, self.commit)
    }

    /// GitHub signs which commit a push to `main` put there, so a bundle
    /// under that same commit is one for a commit on `main`.
    ///
    /// # Errors
    ///
    /// When the token is for another commit.
    pub fn is_from(&self, job: &Job) -> Result<(), Refused> {
        if job.claim("sha") == Some(&self.commit) {
            Ok(())
        } else {
            Err(Refused::OtherCommit)
        }
    }
}

/// Bytes as lowercase hex.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a String can't fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}
