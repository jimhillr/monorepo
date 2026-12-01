//! `chores mr-budget`: the new-MR budget, checked before an agent opens a
//! GitLab merge request (forge decision 0001 point 6; Jim, 2026-11-29:
//! "Yes let's make the limit 30"). Every agent thread opens MRs as the one
//! shared agent account, so nothing else counts them: this does, from
//! GitLab itself, for the current UTC day.
//!
//! It exits 1 once the day's count reaches `[budgets] gitlab_prs_per_day`
//! in standards/reviewers.toml. `--lift` lets one more through when Jim has
//! lifted the limit; it takes a link to his message and prints it, so the
//! reason is on record in the thread.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};

const PROJECT: &str = "jim.hill.r%2Fmonorepo";

/// `[budgets] gitlab_prs_per_day` from standards/reviewers.toml.
pub fn limit(reviewers_toml: &str) -> Result<u64> {
    let v: toml::Value = toml::from_str(reviewers_toml).context("parsing reviewers.toml")?;
    v.get("budgets")
        .and_then(|b| b.get("gitlab_prs_per_day"))
        .and_then(toml::Value::as_integer)
        .and_then(|n| u64::try_from(n).ok())
        .context("reviewers.toml has no [budgets] gitlab_prs_per_day")
}

/// Midnight UTC of the day `secs` falls in, as GitLab's `created_after`
/// wants it (days-from-civil, so no date crate).
pub fn day_start(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T00:00:00Z")
}

/// The MRs today that agents opened: anyone but the project's owner.
pub fn count(mrs: &serde_json::Value, owner: &str) -> u64 {
    let n = mrs
        .as_array()
        .map(|l| {
            l.iter()
                .filter(|m| m["author"]["username"].as_str() != Some(owner))
                .count()
        })
        .unwrap_or(0);
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// The verdict: `Ok` with the line to print, or `Err` with why not.
pub fn verdict(used: u64, limit: u64, lift: Option<&str>) -> std::result::Result<String, String> {
    if used < limit {
        return Ok(format!(
            "mr-budget: {used} of {limit} new MRs used today (UTC); one more is fine"
        ));
    }
    match lift.map(str::trim).filter(|l| !l.is_empty()) {
        Some(why) => Ok(format!(
            "mr-budget: {used} of {limit} used, over the limit by Jim's lift: {why}"
        )),
        None => Err(format!(
            "mr-budget: {used} of {limit} new MRs used today (UTC); don't open another. Wait for 00:00 UTC, add the work to an open MR, or pass --lift <link to Jim's message lifting the limit>"
        )),
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Today's MRs on GitLab, at most 100 (more is over any budget anyway).
/// The token goes to curl on stdin, never on its command line.
fn todays_mrs() -> Result<serde_json::Value> {
    let token = crate::creds::token(crate::creds::GITLAB)?;
    let url = format!(
        "https://gitlab.com/api/v4/projects/{PROJECT}/merge_requests?state=all&created_after={}&per_page=100",
        day_start(now())
    );
    let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let config = format!(
        "url = \"{}\"\nsilent\nshow-error\nheader = \"PRIVATE-TOKEN: {}\"\nwrite-out = \"\\n%{{http_code}}\"\n",
        q(&url),
        q(&token)
    );
    let mut child = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("running curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(config.as_bytes())?;
    }
    let out = child.wait_with_output()?;
    let (body, status) = crate::creds::split_status(&String::from_utf8_lossy(&out.stdout));
    if status != 200 {
        bail!("GitLab answered {status} listing today's MRs");
    }
    serde_json::from_str(&body).context("GitLab's MR list")
}

/// Exit status 0 when one more MR fits (or Jim lifted the limit), 1 when not.
pub fn run(root: &Path, lift: Option<&str>) -> Result<bool> {
    let toml = std::fs::read_to_string(root.join("standards/reviewers.toml"))
        .context("reading standards/reviewers.toml")?;
    let limit = limit(&toml)?;
    let owner = toml::from_str::<toml::Value>(&toml)?
        .get("people")
        .and_then(|p| p.get("jim"))
        .and_then(|o| o.get("gitlab"))
        .and_then(toml::Value::as_str)
        .unwrap_or("jim.hill.r")
        .to_string();
    let used = count(&todays_mrs()?, &owner);
    match verdict(used, limit, lift) {
        Ok(line) => {
            println!("{line}");
            Ok(true)
        }
        Err(why) => {
            eprintln!("{why}");
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_gitlab_limit() {
        let t = "[budgets]\nprs_per_day = 20\ngitlab_prs_per_day = 30\n";
        assert_eq!(limit(t).unwrap(), 30);
        assert!(limit("[budgets]\nprs_per_day = 20\n").is_err());
    }

    #[test]
    fn day_starts_at_utc_midnight() {
        assert_eq!(day_start(0), "1970-01-01T00:00:00Z");
        // 2026-11-29T19:48:00Z
        assert_eq!(day_start(1_795_981_680), "2026-11-29T00:00:00Z");
        // 2028-02-29T12:00:00Z, a leap day
        assert_eq!(day_start(1_835_438_400), "2028-02-29T00:00:00Z");
    }

    #[test]
    fn counts_only_agent_mrs() {
        let mrs = serde_json::json!([
            {"author": {"username": "project_1_bot_x"}},
            {"author": {"username": "jim.hill.r"}},
            {"author": {"username": "project_1_bot_x"}},
        ]);
        assert_eq!(count(&mrs, "jim.hill.r"), 2);
        assert_eq!(
            count(&serde_json::json!({"message": "401"}), "jim.hill.r"),
            0
        );
    }

    #[test]
    fn refuses_at_the_limit_unless_lifted() {
        assert!(verdict(29, 30, None).is_ok());
        assert!(verdict(30, 30, None).is_err());
        assert!(verdict(30, 30, Some("  ")).is_err());
        let ok = verdict(57, 30, Some("https://example.invalid/msg")).unwrap();
        assert!(ok.contains("lift"));
    }
}
