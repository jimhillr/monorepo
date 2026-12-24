//! Health reports that jobs push to pane (pane decision 0003 point 4, as
//! amended 2026-12-23): when a health workflow finishes on `main`, the
//! `pane-report.yml` workflow posts its result to `POST /api/reports`, and
//! pane keeps it in its own D1 database through `product_db`. The lights
//! (`pane_model::lights`) are worked out from the latest report of each
//! workflow, so pane never reads the forge.
//!
//! A report proves where it came from with the forge's short-lived OIDC
//! token: signed by GitHub, for pane's audience, from `pane-report.yml` on
//! `main` of our repository. No stored secret, and a branch or a fork
//! can't send one. Everything here is free of the Workers runtime, so
//! `cargo test` checks it natively; `lib.rs` does the I/O.
//!
//! `migrations/` makes the tables of [`migration`] in two steps, and a test
//! keeps the two equal.

use pane_model::lights::{Run, format_time, parse_time};
use product_db::{Column, Index, Kind, Table};
use serde::Deserialize;

use crate::github_app::b64_decode;

/// The route jobs post their reports to. It is the only route outside
/// Cloudflare Access (the OIDC token is its check) and the only one that
/// writes, so it is not under the read-only `/api/v1`.
pub const REPORTS_PATH: &str = "/api/reports";

/// Who signs GitHub Actions OIDC tokens.
pub const GITHUB_ISSUER: &str = "https://token.actions.githubusercontent.com";

/// Where GitHub publishes the keys it signs them with.
pub const GITHUB_JWKS_URL: &str = "https://token.actions.githubusercontent.com/.well-known/jwks";

/// The audience a reporting job asks its token for.
pub const AUDIENCE: &str = "jimhillr-pane";

/// The only repository whose reports pane takes.
pub const REPOSITORY: &str = "jimhillr/monorepo";

/// The only workflow allowed to report, and only from `main`.
pub const REPORTER: &str = "jimhillr/monorepo/.github/workflows/pane-report.yml@refs/heads/main";

/// Where a reported run must live.
pub const RUN_URL_PREFIX: &str = "https://github.com/jimhillr/monorepo/actions/runs/";

/// How long a report is kept: a quarter and a few days, so the quarterly
/// Infra Mint always has its last report.
pub const KEEP_SECS: u64 = 100 * 24 * 60 * 60;

/// Every report, for history. One row per run.
pub static REPORTS: Table = Table {
    name: "pane_check_reports",
    columns: &[
        // The workflow file, such as `push-main.yml`.
        Column::new("workflow", Kind::Text),
        Column::new("run_url", Kind::Text),
        // `success`, `failure`, `cancelled`, ...
        Column::new("conclusion", Kind::Text),
        // Seconds since the Unix epoch.
        Column::new("finished_at", Kind::Integer),
        Column::new("received_at", Kind::Integer),
        // Last because `migrations/0002` adds it to the table 0001 made.
        Column::optional("detail", Kind::Text),
    ],
    key: &["workflow", "run_url"],
    indexes: &[Index {
        name: "pane_check_reports_by_time",
        columns: &["workflow", "finished_at"],
    }],
};

/// The newest report of each workflow: what the lights read.
pub static LATEST: Table = Table {
    name: "pane_check_latest",
    columns: &[
        Column::new("workflow", Kind::Text),
        Column::new("run_url", Kind::Text),
        Column::new("conclusion", Kind::Text),
        Column::new("finished_at", Kind::Integer),
        Column::new("received_at", Kind::Integer),
        // Last because `migrations/0002` adds it to the table 0001 made.
        Column::optional("detail", Kind::Text),
    ],
    key: &["workflow"],
    indexes: &[],
};

/// Every table pane keeps.
pub static ALL: [&Table; 2] = [&REPORTS, &LATEST];

/// The migration that would make pane's tables as they are now: what
/// `migrations/0001` and `0002` make between them.
///
/// # Errors
///
/// A table `product_db` refuses.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&ALL)
}

/// The claims pane checks in a reporting job's OIDC token.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct JobClaims {
    #[serde(default)]
    pub iss: String,
    #[serde(default)]
    pub aud: String,
    #[serde(default)]
    pub exp: u64,
    #[serde(default)]
    pub nbf: Option<u64>,
    #[serde(default)]
    pub repository: String,
    #[serde(default, rename = "ref")]
    pub git_ref: String,
    #[serde(default)]
    pub job_workflow_ref: String,
}

/// The claims of a JWT, read without checking its signature (the caller
/// checks it with the signing key).
///
/// # Errors
///
/// Why the token can't be read.
pub fn read_claims(token: &str) -> Result<JobClaims, String> {
    let body = token
        .split('.')
        .nth(1)
        .ok_or_else(|| "the token isn't a JWT".to_string())?;
    let standard: String = body
        .chars()
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            c => c,
        })
        .collect();
    let bytes = b64_decode(&standard)?;
    serde_json::from_slice(&bytes).map_err(|_| "the token's claims aren't JSON".to_string())
}

/// Whether a reporting job's claims say it is `pane-report.yml` on `main`
/// of our repository, for pane, and still in date.
///
/// # Errors
///
/// The first claim that doesn't match, said plainly.
pub fn check_claims(claims: &JobClaims, now: u64) -> Result<(), String> {
    if claims.iss != GITHUB_ISSUER {
        return Err("the token isn't from GitHub Actions".into());
    }
    if claims.aud != AUDIENCE {
        return Err(format!("the token is for {:?}, not {AUDIENCE}", claims.aud));
    }
    if claims.exp <= now {
        return Err("the token has expired".into());
    }
    if claims.nbf.is_some_and(|nbf| nbf > now + 60) {
        return Err("the token isn't valid yet".into());
    }
    if claims.repository != REPOSITORY {
        return Err("the token is from another repository".into());
    }
    if claims.git_ref != "refs/heads/main" || claims.job_workflow_ref != REPORTER {
        return Err("only pane-report.yml on main may report".into());
    }
    Ok(())
}

/// What a reporting job posts: one finished run of one workflow, or what
/// Dependabot's runs or the stored eval coverage say.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReportBody {
    /// The workflow file, such as `push-main.yml`.
    pub workflow: String,
    pub conclusion: String,
    /// `YYYY-MM-DDTHH:MM:SSZ`.
    pub finished_at: String,
    pub run_url: String,
    /// What it found, in plain words, when a conclusion isn't enough.
    #[serde(default)]
    pub detail: Option<String>,
}

/// A checked report, ready to keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub workflow: String,
    pub conclusion: String,
    pub finished_at: u64,
    pub run_url: String,
    pub detail: Option<String>,
}

/// The longest detail pane keeps, in characters.
const MAX_DETAIL: usize = 300;

/// The conclusions a forge can give a finished run.
const CONCLUSIONS: [&str; 8] = [
    "success",
    "failure",
    "timed_out",
    "startup_failure",
    "cancelled",
    "skipped",
    "neutral",
    "action_required",
];

/// Checks a posted report against the workflows the lights read.
///
/// # Errors
///
/// Why pane won't keep it.
pub fn check_body(text: &str, workflows: &[String], now: u64) -> Result<Checked, String> {
    if text.len() > 2048 {
        return Err("a report is at most 2 KB".into());
    }
    let body: ReportBody =
        serde_json::from_str(text).map_err(|_| "the report isn't the expected JSON".to_string())?;
    if !workflows.contains(&body.workflow) {
        return Err(format!(
            "{:?} isn't a workflow the lights read",
            body.workflow
        ));
    }
    if !CONCLUSIONS.contains(&body.conclusion.as_str()) {
        return Err(format!("{:?} isn't a run conclusion", body.conclusion));
    }
    let finished_at =
        parse_time(&body.finished_at).ok_or_else(|| "finished_at isn't a UTC time".to_string())?;
    if finished_at > now + 300 {
        return Err("finished_at is in the future".into());
    }
    let id = body
        .run_url
        .strip_prefix(RUN_URL_PREFIX)
        .unwrap_or_default();
    if id.is_empty() || id.len() > 20 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err("run_url isn't one of our runs".into());
    }
    if let Some(detail) = &body.detail
        && (detail.trim().is_empty()
            || detail.chars().count() > MAX_DETAIL
            || detail.chars().any(char::is_control))
    {
        return Err(format!(
            "detail is one line of 1 to {MAX_DETAIL} characters"
        ));
    }
    Ok(Checked {
        workflow: body.workflow,
        conclusion: body.conclusion,
        finished_at,
        run_url: body.run_url,
        detail: body.detail,
    })
}

/// One row of [`LATEST`], as D1 returns it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LatestRow {
    pub workflow: String,
    pub run_url: String,
    pub conclusion: String,
    pub finished_at: i64,
    #[serde(default)]
    pub detail: Option<String>,
}

impl LatestRow {
    /// The run the lights read.
    #[must_use]
    pub fn run(&self) -> Run {
        Run {
            conclusion: Some(self.conclusion.clone()),
            updated_at: format_time(u64::try_from(self.finished_at).unwrap_or_default()),
            html_url: self.run_url.clone(),
            detail: self.detail.clone(),
        }
    }
}

/// Whether `report` should replace `current` as the workflow's latest: a
/// newer run, or the same run reported again. An older run arriving late
/// (a backfill, a slow event) is kept for history only.
#[must_use]
pub fn is_newer(report: &Checked, current: Option<&LatestRow>) -> bool {
    current.is_none_or(|c| {
        i64::try_from(report.finished_at).unwrap_or(i64::MAX) >= c.finished_at
            || report.run_url == c.run_url
    })
}

/// The time before which reports are dropped.
#[must_use]
pub fn keep_after(now: u64) -> i64 {
    i64::try_from(now.saturating_sub(KEEP_SECS)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_798_000_000;

    fn claims() -> JobClaims {
        JobClaims {
            iss: GITHUB_ISSUER.into(),
            aud: AUDIENCE.into(),
            exp: NOW + 300,
            nbf: Some(NOW - 10),
            repository: REPOSITORY.into(),
            git_ref: "refs/heads/main".into(),
            job_workflow_ref: REPORTER.into(),
        }
    }

    fn workflows() -> Vec<String> {
        vec!["push-main.yml".into(), "nightly-ci.yml".into()]
    }

    #[test]
    fn the_migration_files_make_the_tables() {
        let now = migration().unwrap();
        assert_eq!(
            include_str!("../migrations/0001_pane_reports.sql"),
            now.replace("  detail TEXT,\n", ""),
            "migrations/0001 then a column in a later file should make reports::migration()"
        );
        assert_eq!(now.matches("  detail TEXT,\n").count(), ALL.len());
        let added = include_str!("../migrations/0002_pane_report_detail.sql");
        for table in ALL {
            let sql = format!("ALTER TABLE {} ADD COLUMN detail TEXT;\n", table.name);
            assert!(added.contains(&sql), "0002 should have {sql}");
        }
    }

    #[test]
    fn keeps_a_short_detail() {
        let check = |detail: &str| {
            let body = serde_json::json!({
                "workflow": "push-main.yml",
                "conclusion": "failure",
                "finished_at": format_time(NOW - 60),
                "run_url": format!("{RUN_URL_PREFIX}1"),
                "detail": detail,
            });
            check_body(&body.to_string(), &workflows(), NOW)
        };
        let kept = check("11.5% met").unwrap();
        assert_eq!(kept.detail.as_deref(), Some("11.5% met"));
        for bad in ["", " ", "two\nlines", &"x".repeat(MAX_DETAIL + 1)] {
            assert!(check(bad).unwrap_err().contains("detail"), "{bad:?}");
        }
    }

    #[test]
    fn only_pane_report_on_main_of_our_repo_may_report() {
        assert_eq!(check_claims(&claims(), NOW), Ok(()));
        let refuse = |c: JobClaims| check_claims(&c, NOW).unwrap_err();
        assert!(
            refuse(JobClaims {
                iss: "https://evil".into(),
                ..claims()
            })
            .contains("GitHub")
        );
        assert!(
            refuse(JobClaims {
                aud: "other".into(),
                ..claims()
            })
            .contains("not jimhillr-pane")
        );
        assert!(
            refuse(JobClaims {
                exp: NOW,
                ..claims()
            })
            .contains("expired")
        );
        assert!(
            refuse(JobClaims {
                nbf: Some(NOW + 600),
                ..claims()
            })
            .contains("valid yet")
        );
        assert!(
            refuse(JobClaims {
                repository: "fork/monorepo".into(),
                ..claims()
            })
            .contains("another")
        );
        assert!(
            refuse(JobClaims {
                git_ref: "refs/heads/claude/x".into(),
                ..claims()
            })
            .contains("main")
        );
        assert!(
            refuse(JobClaims {
                job_workflow_ref: "jimhillr/monorepo/.github/workflows/other.yml@refs/heads/main"
                    .into(),
                ..claims()
            })
            .contains("pane-report.yml")
        );
        assert!(
            refuse(JobClaims {
                job_workflow_ref:
                    "jimhillr/monorepo/.github/workflows/pane-report.yml@refs/heads/x".into(),
                ..claims()
            })
            .contains("main")
        );
    }

    #[test]
    fn reads_claims_from_a_jwt() {
        let payload = r#"{"iss":"https://token.actions.githubusercontent.com","aud":"jimhillr-pane","exp":5,"repository":"jimhillr/monorepo","ref":"refs/heads/main","job_workflow_ref":"r"}"#;
        let token = format!("e30.{}.c2ln", crate::github_app::b64url(payload.as_bytes()));
        let read = read_claims(&token).unwrap();
        assert_eq!(read.git_ref, "refs/heads/main");
        assert_eq!(read.exp, 5);
        assert!(read_claims("nope").is_err());
        assert!(read_claims("a.!!.c").is_err());
    }

    #[test]
    fn keeps_only_well_formed_reports_of_known_workflows() {
        let body = |w: &str, c: &str, at: &str, url: &str| {
            format!(
                r#"{{"workflow":"{w}","conclusion":"{c}","finished_at":"{at}","run_url":"{url}"}}"#
            )
        };
        let run = "https://github.com/jimhillr/monorepo/actions/runs/51246335843";
        let at = format_time(NOW - 60);
        let ok = check_body(
            &body("push-main.yml", "success", &at, run),
            &workflows(),
            NOW,
        )
        .unwrap();
        assert_eq!(ok.finished_at, NOW - 60);
        assert_eq!(ok.workflow, "push-main.yml");
        let refuse = |text: String| check_body(&text, &workflows(), NOW).unwrap_err();
        assert!(refuse(body("other.yml", "success", &at, run)).contains("isn't a workflow"));
        assert!(refuse(body("push-main.yml", "great", &at, run)).contains("conclusion"));
        assert!(refuse(body("push-main.yml", "success", "yesterday", run)).contains("UTC"));
        assert!(
            refuse(body(
                "push-main.yml",
                "success",
                &format_time(NOW + 3600),
                run
            ))
            .contains("future")
        );
        assert!(
            refuse(body(
                "push-main.yml",
                "success",
                &at,
                "https://github.com/fork/monorepo/actions/runs/1"
            ))
            .contains("our runs")
        );
        assert!(
            refuse(body(
                "push-main.yml",
                "success",
                &at,
                &format!("{RUN_URL_PREFIX}1/x")
            ))
            .contains("our runs")
        );
        assert!(refuse("{}".into()).contains("JSON"));
        assert!(refuse("x".repeat(3000)).contains("2 KB"));
    }

    #[test]
    fn a_late_older_report_doesnt_replace_the_latest() {
        let current = LatestRow {
            workflow: "push-main.yml".into(),
            run_url: format!("{RUN_URL_PREFIX}2"),
            conclusion: "failure".into(),
            finished_at: 2000,
            detail: Some("said so".into()),
        };
        let report = |at: u64, id: u32| Checked {
            workflow: "push-main.yml".into(),
            conclusion: "success".into(),
            finished_at: at,
            run_url: format!("{RUN_URL_PREFIX}{id}"),
            detail: None,
        };
        assert!(is_newer(&report(1000, 1), None));
        assert!(is_newer(&report(3000, 3), Some(&current)));
        assert!(!is_newer(&report(1000, 1), Some(&current)));
        assert!(is_newer(&report(1000, 2), Some(&current)));
        assert_eq!(current.run().updated_at, "1970-01-01T00:33:20Z");
        assert_eq!(current.run().detail.as_deref(), Some("said so"));
        assert_eq!(keep_after(KEEP_SECS + 5), 5);
    }
}
