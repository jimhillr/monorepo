//! One run: what a caller asks for ([`RunRequest`]), what the Worker hands
//! the Container ([`ContainerAsk`]), what the Container answers
//! ([`ContainerAnswer`]) and what is kept in R2 ([`RunResult`], under
//! [`log_key`] and [`result_key`]).
//!
//! Plain Rust shared by the Worker and the Container binary, so `cargo test`
//! checks every rule natively.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::step::Step;
use crate::tofu::{STACK, Stack, TofuAsk};

/// The newest commit on `main`, the one revision a caller may name instead
/// of a commit id (for scheduled jobs, such as the daily self-test).
pub const MAIN: &str = "main";

/// The most bytes of a step's log kept; past it the log is cut and says so.
pub const MAX_LOG: usize = 1024 * 1024;

/// The most bytes of the file a step makes ([`Step::output_key`]). The eval
/// results were about 2.5 MB in December 2026.
pub const MAX_OUTPUT: usize = 8 * 1024 * 1024;

/// The most bytes of a request body read.
pub const MAX_REQUEST: usize = 16 * 1024;

/// The most bytes of the ask the Worker hands the Container: a request, and
/// for an `OpenTofu` step its state, whose quotes are escaped once more.
pub const MAX_ASK: usize = 2 * crate::tofu::MAX_STATE + 256 * 1024;

/// The most bytes of an earlier run's file handed to a step
/// ([`Step::reads_key`]). Eight days of live checks were about 330 KB in
/// December 2026.
pub const MAX_EARLIER: usize = crate::tofu::MAX_STATE;

/// The most inputs a request may carry, and the longest one.
const MAX_INPUTS: usize = 16;
const MAX_INPUT_BYTES: usize = 1024;

/// What a caller sends to `POST /run`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunRequest {
    /// A step's name from the allow-list ([`Step::named`]).
    pub step: String,
    /// The commit to check out: 40 lowercase hex characters, or the step's
    /// own branch ([`Step::branch`], [`MAIN`] for most).
    pub sha: String,
    /// The step's inputs, by name; only names the step accepts.
    #[serde(default)]
    pub inputs: BTreeMap<String, String>,
}

impl RunRequest {
    /// The step to run, once every field is checked.
    ///
    /// # Errors
    ///
    /// When the step isn't on the allow-list, the commit isn't a full id
    /// or the step's branch, or an input is unknown to the step or too long.
    pub fn check(&self) -> Result<Step, String> {
        let step = Step::named(&self.step)
            .ok_or_else(|| format!("{:?} is not a step the runner runs", self.step))?;
        if self.sha != step.branch() && !is_commit_id(&self.sha) {
            return Err(format!(
                "sha must be a full 40-character commit id or {:?}, not {:?}",
                step.branch(),
                self.sha
            ));
        }
        if step.holds_credentials() && self.sha != step.branch() {
            return Err(format!(
                "{} holds credentials, so it runs only on {:?}",
                step.name(),
                step.branch()
            ));
        }
        if self.inputs.len() > MAX_INPUTS {
            return Err(format!("at most {MAX_INPUTS} inputs"));
        }
        for (name, value) in &self.inputs {
            if !step.inputs().contains(&name.as_str()) {
                return Err(format!("{} takes no input {name:?}", step.name()));
            }
            if value.len() > MAX_INPUT_BYTES {
                return Err(format!("input {name:?} is over {MAX_INPUT_BYTES} bytes"));
            }
        }
        if step.inputs().contains(&STACK) {
            self.stack()?;
        }
        Ok(step)
    }

    /// The stack an `OpenTofu` step works on.
    ///
    /// # Errors
    ///
    /// When the request names none, or one that `infra` doesn't have.
    pub fn stack(&self) -> Result<Stack, String> {
        let name = self.inputs.get(STACK).map_or("", String::as_str);
        Stack::named(name).ok_or_else(|| format!("{name:?} is not a stack"))
    }
}

/// 40 lowercase hex characters.
#[must_use]
pub fn is_commit_id(sha: &str) -> bool {
    sha.len() == 40 && sha.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// What the Worker hands the Container for one run.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContainerAsk {
    /// The run's id ([`run_id`]).
    pub id: String,
    /// The step's name, checked again by the Container.
    pub step: String,
    /// The commit, or [`MAIN`].
    pub sha: String,
    /// The step's inputs.
    #[serde(default)]
    pub inputs: BTreeMap<String, String>,
    /// The repository's HTTPS clone URL (the Worker's `CHECKOUT_FROM`).
    pub source: String,
    /// A read-only forge token minted for this run, if the source needs
    /// one. Never logged, never stored, and cut out of the step's log.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// What an `OpenTofu` step needs besides the checkout, only for one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tofu: Option<TofuAsk>,
    /// The file at the step's [`Step::reads_key`], or `None` before the first
    /// run that makes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earlier: Option<String>,
}

// Hand-written so a token never reaches a log through `{:?}`.
impl fmt::Debug for ContainerAsk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContainerAsk")
            .field("id", &self.id)
            .field("step", &self.step)
            .field("sha", &self.sha)
            .field("inputs", &self.inputs)
            .field("source", &self.source)
            .field("token", &self.token.as_ref().map(|_| "<redacted>"))
            .field("tofu", &self.tofu)
            .field("earlier", &self.earlier.as_ref().map(String::len))
            .finish()
    }
}

impl ContainerAsk {
    /// The step to run, once every field is checked as a [`RunRequest`]
    /// would be, and the source is an HTTPS URL with no credentials in it.
    ///
    /// # Errors
    ///
    /// As [`RunRequest::check`], or when the id or source is malformed.
    pub fn check(&self) -> Result<Step, String> {
        let request = RunRequest {
            step: self.step.clone(),
            sha: self.sha.clone(),
            inputs: self.inputs.clone(),
        };
        let step = request.check()?;
        match (&self.tofu, step) {
            (Some(tofu), Step::InfraDrift) => tofu.check(request.stack()?)?,
            (None, Step::InfraDrift) => return Err("no state or credentials".to_string()),
            (Some(_), _) => return Err(format!("{} takes no credentials", step.name())),
            (None, _) => {}
        }
        if let Some(earlier) = &self.earlier {
            if step.reads_key().is_none() {
                return Err(format!("{} reads no earlier file", step.name()));
            }
            if earlier.len() > MAX_EARLIER {
                return Err(format!("the earlier file is over {MAX_EARLIER} bytes"));
            }
        }
        if !is_run_id(&self.id) {
            return Err(format!("{:?} is not a run id", self.id));
        }
        check_source(&self.source)?;
        Ok(step)
    }

    /// Every value that must never reach a log.
    #[must_use]
    pub fn secrets(&self) -> Vec<&str> {
        let tofu = self.tofu.iter().flat_map(|tofu| tofu.env.values());
        self.token.iter().chain(tofu).map(String::as_str).collect()
    }
}

/// An HTTPS URL with a host and no user name or password in it: a token
/// travels only in [`ContainerAsk::token`].
///
/// # Errors
///
/// When `source` isn't such a URL.
pub fn check_source(source: &str) -> Result<(), String> {
    // The source is never echoed: a refused one may hold a credential.
    let rest = source
        .strip_prefix("https://")
        .ok_or("the source must be an https:// URL")?;
    let host = rest.split('/').next().unwrap_or_default();
    if host.contains('@') {
        return Err("the source must not hold a user name or password".to_string());
    }
    if host.is_empty() || rest.contains(char::is_whitespace) {
        return Err("the source is not a plain https URL".to_string());
    }
    Ok(())
}

/// What the Container answers for one run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContainerAnswer {
    /// The step's exit code: 0 for success. A checkout failure or a time-out
    /// is not 0.
    pub exit_code: i32,
    /// True when the step ran past its timeout and was abandoned.
    pub timed_out: bool,
    /// The commit actually checked out (the resolved id when asked for
    /// [`MAIN`]), or empty when the checkout failed.
    pub commit: String,
    /// What the step printed, at most [`MAX_LOG`] bytes, secrets cut out.
    pub log: String,
    /// What the step found, in names only: for the drift check, the
    /// resources that differ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub found: Vec<String>,
    /// The file the step made, for the Worker to keep at
    /// [`Step::output_key`], at most [`MAX_OUTPUT`] bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
}

/// The exit code for a run that never got to its step (a bad ask, a failed
/// checkout); a time-out uses [`TIMED_OUT`]. Both follow `timeout(1)`'s
/// habit of codes a real step doesn't use.
pub const NOT_RUN: i32 = 125;
/// The exit code for a step abandoned at its timeout.
pub const TIMED_OUT: i32 = 124;

/// What is kept in R2 as `runs/<id>/result.json` and answered to the caller.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunResult {
    pub id: String,
    pub step: String,
    /// The commit asked for: an id or [`MAIN`].
    pub sha: String,
    /// The commit checked out, or empty when none was.
    pub commit: String,
    pub exit_code: i32,
    pub timed_out: bool,
    /// [`ContainerAnswer::found`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub found: Vec<String>,
    /// Where the log is in R2.
    pub log_key: String,
    pub log_bytes: usize,
    pub started_at: String,
    pub finished_at: String,
    /// Why the run didn't happen or the Container didn't answer, if so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl RunResult {
    /// True when the step ran and exited 0.
    #[must_use]
    pub fn passed(&self) -> bool {
        self.exit_code == 0 && !self.timed_out && self.error.is_none()
    }
}

/// `runs/<id>/log.txt`.
#[must_use]
pub fn log_key(id: &str) -> String {
    format!("runs/{id}/log.txt")
}

/// `runs/<id>/result.json`.
#[must_use]
pub fn result_key(id: &str) -> String {
    format!("runs/{id}/result.json")
}

/// The daily self-test's latest result, kept beside the runs so one read
/// shows whether the runner works.
pub const SELF_TEST_KEY: &str = "runs/self-test.json";

/// A run's id: the UTC start time to the millisecond, the step and the
/// first 7 characters of the commit, such as
/// `20261223T053000123Z-git-log-89b653d`. The one `Runner` runs one step at
/// a time, so the millisecond keeps ids unique, and the id sorts by time.
#[must_use]
pub fn run_id(epoch_ms: u64, step: Step, sha: &str) -> String {
    let short = sha.get(..7).unwrap_or(sha);
    format!("{}-{}-{short}", compact_utc(epoch_ms), step.name())
}

/// The shape [`run_id`] makes: no `/`, `..` or spaces, so it is safe in an
/// R2 key and a file path.
#[must_use]
pub fn is_run_id(id: &str) -> bool {
    (20..=80).contains(&id.len())
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'T' || b == b'Z'
        })
}

/// `YYYYMMDDTHHMMSSmmmZ` for a Unix time in milliseconds.
#[must_use]
pub fn compact_utc(epoch_ms: u64) -> String {
    let (y, mo, d, h, mi, s, ms) = civil(epoch_ms);
    format!("{y:04}{mo:02}{d:02}T{h:02}{mi:02}{s:02}{ms:03}Z")
}

/// RFC 3339 UTC (`2026-12-23T05:30:00.123Z`) for a Unix time in
/// milliseconds.
#[must_use]
pub fn rfc3339(epoch_ms: u64) -> String {
    let (y, mo, d, h, mi, s, ms) = civil(epoch_ms);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ms:03}Z")
}

/// Year, month, day, hour, minute, second and millisecond of a Unix time
/// (Howard Hinnant's `civil_from_days`).
fn civil(epoch_ms: u64) -> (u64, u64, u64, u64, u64, u64, u64) {
    let ms = epoch_ms % 1000;
    let secs = epoch_ms / 1000;
    let (days, day_secs) = (secs / 86_400, secs % 86_400);
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + u64::from(m <= 2);
    (
        y,
        m,
        d,
        day_secs / 3600,
        day_secs % 3600 / 60,
        day_secs % 60,
        ms,
    )
}

/// `log` with every copy of each of `secrets` replaced, cut to [`MAX_LOG`] bytes on
/// a character boundary with a note when it was longer.
#[must_use]
pub fn clean_log(log: &str, secrets: &[&str]) -> String {
    let mut log = log.to_string();
    for secret in secrets.iter().filter(|s| !s.is_empty()) {
        log = log.replace(secret, "<redacted>");
    }
    if log.len() > MAX_LOG {
        const NOTE: &str = "\n[log cut at 1 MiB]\n";
        let mut end = MAX_LOG - NOTE.len();
        while !log.is_char_boundary(end) {
            end -= 1;
        }
        log.truncate(end);
        log.push_str(NOTE);
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "89b653d0123456789abcdef0123456789abcdef0";

    fn request(step: &str, sha: &str) -> RunRequest {
        RunRequest {
            step: step.to_string(),
            sha: sha.to_string(),
            inputs: BTreeMap::new(),
        }
    }

    #[test]
    fn a_known_step_on_a_full_commit_or_main_is_accepted() {
        assert_eq!(request("git-log", SHA).check(), Ok(Step::GitLog));
        assert_eq!(request("git-log", MAIN).check(), Ok(Step::GitLog));
    }

    #[test]
    fn commands_short_ids_and_other_refs_are_refused() {
        assert!(request("sh -c id", SHA).check().is_err());
        for sha in [
            "89b653d",
            "HEAD",
            "refs/heads/main",
            "master",
            &SHA.to_uppercase(),
            "",
        ] {
            assert!(request("git-log", sha).check().is_err(), "{sha:?}");
        }
    }

    #[test]
    fn a_branch_goes_only_with_its_own_step() {
        assert_eq!(
            request("eval-results", "evals-results").check(),
            Ok(Step::EvalResults)
        );
        assert_eq!(request("eval-results", SHA).check(), Ok(Step::EvalResults));
        assert!(request("eval-results", MAIN).check().is_err());
        assert!(request("git-log", "evals-results").check().is_err());
        assert!(is_run_id(&run_id(0, Step::EvalResults, "evals-results")));
    }

    #[test]
    fn inputs_the_step_does_not_take_are_refused() {
        let mut r = request("git-log", SHA);
        r.inputs.insert("args".into(), "--all".into());
        assert!(r.check().is_err());
    }

    #[test]
    fn unknown_fields_are_refused() {
        let body = format!(r#"{{"step":"git-log","sha":"{SHA}","argv":["sh"]}}"#);
        assert!(serde_json::from_str::<RunRequest>(&body).is_err());
        let body = format!(r#"{{"step":"git-log","sha":"{SHA}"}}"#);
        assert!(serde_json::from_str::<RunRequest>(&body).is_ok());
    }

    #[test]
    fn ids_sort_by_time_and_are_safe_in_keys() {
        // 2026-12-23T05:30:00.123Z
        let id = run_id(1_798_003_800_123, Step::GitLog, SHA);
        assert_eq!(id, "20261223T053000123Z-git-log-89b653d");
        assert!(is_run_id(&id));
        assert_eq!(log_key(&id), format!("runs/{id}/log.txt"));
        assert_eq!(result_key(&id), format!("runs/{id}/result.json"));
        assert_eq!(
            run_id(1_798_003_800_123, Step::GitLog, MAIN),
            "20261223T053000123Z-git-log-main"
        );
        for bad in ["../x", "a/b", "20261223T053000123Z git", ""] {
            assert!(!is_run_id(bad), "{bad:?}");
        }
    }

    #[test]
    fn times_are_utc() {
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(rfc3339(951_782_400_000), "2000-02-29T00:00:00.000Z");
        assert_eq!(rfc3339(1_798_003_800_123), "2026-12-23T05:30:00.123Z");
    }

    #[test]
    fn the_source_is_plain_https() {
        assert!(check_source("https://github.com/jimhillr/monorepo.git").is_ok());
        for bad in [
            "http://github.com/x.git",
            "https://x-access-token:abc@github.com/x.git",
            "file:///etc",
            "https:///x",
            "git@github.com:x.git",
        ] {
            assert!(check_source(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_token_never_shows_in_debug_or_the_log() {
        let ask = ContainerAsk {
            id: run_id(0, Step::GitLog, SHA),
            step: "git-log".into(),
            sha: SHA.into(),
            inputs: BTreeMap::new(),
            source: "https://github.com/jimhillr/monorepo.git".into(),
            token: Some("ghs_secret123".into()),
            tofu: None,
            earlier: None,
        };
        assert!(!format!("{ask:?}").contains("ghs_secret123"));
        assert_eq!(ask.check(), Ok(Step::GitLog));
        assert_eq!(
            clean_log("auth ghs_secret123 ok", &ask.secrets()),
            "auth <redacted> ok"
        );
    }

    fn drift(stack: Stack) -> ContainerAsk {
        ContainerAsk {
            id: run_id(0, Step::InfraDrift, MAIN),
            step: "infra-drift".into(),
            sha: MAIN.into(),
            inputs: [(STACK.to_string(), stack.name().to_string())].into(),
            source: "https://github.com/jimhillr/monorepo.git".into(),
            token: None,
            tofu: Some(crate::tofu::tests::ask(stack)),
            earlier: None,
        }
    }

    /// Anyone can push a commit to a fork and it can be fetched by its id,
    /// so credentials only ever meet what landed on `main`.
    #[test]
    fn a_step_with_credentials_runs_only_main() {
        let mut ask = drift(Stack::Auth0);
        assert_eq!(ask.check(), Ok(Step::InfraDrift));
        ask.sha = SHA.into();
        assert!(ask.check().unwrap_err().contains("runs only on"));
    }

    #[test]
    fn an_opentofu_step_needs_its_stack_and_no_other_step_gets_credentials() {
        for inputs in [vec![], vec![(STACK, "nope")], vec![(STACK, "../auth0")]] {
            let mut r = request("infra-drift", MAIN);
            r.inputs = inputs
                .into_iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect();
            assert!(r.check().unwrap_err().ends_with("is not a stack"));
        }
        let mut bare = drift(Stack::Github);
        bare.tofu = None;
        assert!(bare.check().is_err());
        let mut other = drift(Stack::Auth0);
        other.inputs = drift(Stack::Cloudflare).inputs;
        assert!(other.check().is_err(), "another stack's credentials");
        let mut log = drift(Stack::Auth0);
        log.step = "git-log".into();
        log.inputs.clear();
        assert!(log.check().unwrap_err().contains("takes no credentials"));
    }

    #[test]
    fn only_a_step_that_reads_an_earlier_file_gets_one() {
        let mut ask = ContainerAsk {
            id: run_id(0, Step::EvalsObserve, MAIN),
            step: "evals-observe".into(),
            sha: MAIN.into(),
            inputs: BTreeMap::new(),
            source: "https://github.com/jimhillr/monorepo.git".into(),
            token: None,
            tofu: None,
            earlier: Some("{}\n".into()),
        };
        assert_eq!(ask.check(), Ok(Step::EvalsObserve));
        ask.earlier = Some("x".repeat(MAX_EARLIER + 1));
        assert!(ask.check().unwrap_err().contains("is over"));
        ask.step = "zizmor".into();
        assert!(ask.check().unwrap_err().contains("reads no earlier file"));
        ask.earlier = None;
        assert_eq!(ask.check(), Ok(Step::Zizmor));
    }

    #[test]
    fn every_credential_is_cut_from_the_log_and_debug() {
        let ask = drift(Stack::Auth0);
        assert_eq!(ask.secrets().len(), 4);
        let said = ask.secrets().join(" and ");
        let clean = clean_log(&said, &ask.secrets());
        assert!(!clean.contains("-value"), "{clean}");
        assert!(!format!("{ask:?}").contains("-value"));
    }

    #[test]
    fn long_logs_are_cut_on_a_character_boundary() {
        let log = "é".repeat(MAX_LOG);
        let cut = clean_log(&log, &[]);
        assert!(cut.len() <= MAX_LOG);
        assert!(cut.ends_with("[log cut at 1 MiB]\n"));
    }

    #[test]
    fn a_result_passes_only_on_exit_zero() {
        let mut r = RunResult {
            id: "x".into(),
            step: "git-log".into(),
            sha: SHA.into(),
            commit: SHA.into(),
            exit_code: 0,
            timed_out: false,
            found: Vec::new(),
            log_key: log_key("x"),
            log_bytes: 0,
            started_at: rfc3339(0),
            finished_at: rfc3339(0),
            error: None,
        };
        assert!(r.passed());
        r.exit_code = TIMED_OUT;
        r.timed_out = true;
        assert!(!r.passed());
    }
}
