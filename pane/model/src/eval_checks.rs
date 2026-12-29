//! What the job runner's eval results (`reports/requirements.json`,
//! `operate/job_runner`) say to two lights: **Eval coverage**, the figure
//! with the daily live checks counted, and **Live checks**, whether those
//! checks still run. CI posts a coverage figure too, but without the live
//! checks, because their results stay in our own storage. No I/O.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Health;
use crate::job_lights::named;
use crate::job_reports::LATE;
use crate::lights::{Lookup, Run, parse_time, whole_seconds};
use crate::requirements::{EvalRun, ProjectRequirements, RunStatus};

/// The stage the daily live checks' results are stored under.
const OBSERVE: &str = "observe";

/// `requirements.json`: a `verdicts.json` with every eval's newest runs.
#[derive(Deserialize)]
pub(crate) struct Results {
    generated_at: String,
    coverage: Coverage,
    projects: Vec<ProjectRequirements>,
}

/// The repo's eval coverage (`evals/cli/src/coverage.rs`, `RepoCoverage`).
#[derive(Deserialize)]
struct Coverage {
    projects: usize,
    projects_with_requirements: usize,
    judged_percent: f64,
    warn_below: f64,
}

impl Results {
    /// The newest live check's time, and every eval's result from that run.
    /// One run gives all its results the same time.
    fn live(&self) -> Option<(&str, BTreeMap<String, RunStatus>)> {
        let found: Vec<(String, &EvalRun)> = self
            .projects
            .iter()
            .flat_map(|p| p.requirements.iter().map(move |r| (&p.project, r)))
            .flat_map(|(project, r)| r.evals.iter().map(move |e| (project, e)))
            .filter(|(_, e)| e.stage == OBSERVE)
            .filter_map(|(project, e)| Some((format!("{project} {}", e.eval), e.latest()?)))
            .collect();
        // RFC 3339 times in UTC sort as text.
        let at = found.iter().map(|(_, run)| run.at.as_str()).max()?;
        let run = found
            .iter()
            .filter(|(_, run)| run.at == at && run.status != RunStatus::Skip)
            .map(|(name, run)| (name.clone(), run.status))
            .collect();
        Some((at, run))
    }
}

/// The **Live checks** light. A run that fails keeps no results, so the
/// newest one's time is the last good run's, and the light goes late, "No
/// report", 2 days after it.
pub(crate) fn live_checks(results: &Results) -> Lookup {
    let Some((at, run)) = results.live() else {
        return Lookup::NoAnswer("no report: the daily live checks have no good run".into());
    };
    let failing: Vec<String> = run
        .iter()
        .filter(|(_, status)| **status != RunStatus::Pass)
        .map(|(name, _)| name.clone())
        .collect();
    let all = run.len();
    let (light, reason) = if failing.is_empty() {
        (Health::Green, format!("all {all} live checks passed"))
    } else {
        (
            Health::Amber,
            format!(
                "{} of {all} live checks failed: {}",
                failing.len(),
                named(failing.iter())
            ),
        )
    };
    Lookup::Reported {
        light,
        reason,
        at: at.to_owned(),
    }
}

/// The **Eval coverage** light's figure: the job runner's while it is under
/// 2 days old, because only it counts the live checks, even when CI posted
/// one since. After that, whichever is newer. `posted` is CI's, and `answer`
/// what the bucket said.
#[must_use]
pub fn coverage(posted: Lookup, answer: &Result<Option<String>, String>, now: u64) -> Lookup {
    let Ok(Some(text)) = answer else {
        return posted;
    };
    let Ok(results) = serde_json::from_str::<Results>(text) else {
        return posted;
    };
    let updated_at = whole_seconds(&results.generated_at);
    let Some(at) = parse_time(&updated_at) else {
        return posted;
    };
    let posted_at = match &posted {
        Lookup::Found(Some(run)) => parse_time(&run.updated_at),
        _ => None,
    };
    let recent = |at: u64| now.saturating_sub(at) <= LATE;
    if !recent(at) && posted_at.is_some_and(|posted| posted >= at) {
        return posted;
    }
    let live = results
        .live()
        .and_then(|(at, _)| parse_time(&whole_seconds(at)))
        .is_some_and(recent);
    Lookup::Found(Some(Run {
        conclusion: Some(conclusion(&results.coverage).into()),
        updated_at,
        html_url: String::new(),
        detail: Some(detail(&results.coverage, live)),
    }))
}

/// The badge's colours: green from the warning level, yellow from three
/// quarters of it.
fn conclusion(c: &Coverage) -> &'static str {
    if c.judged_percent >= c.warn_below {
        "success"
    } else if c.judged_percent >= c.warn_below * 0.75 {
        "neutral"
    } else {
        "failure"
    }
}

/// The words `pane-report.yml` uses, and whether the live checks count.
fn detail(c: &Coverage, live: bool) -> String {
    let counted = if live {
        "with the daily live checks"
    } else {
        "without the daily live checks, which have had no good run for 2 days"
    };
    format!(
        "{}% of what must work is proven in production ({counted}), averaged over {} projects ({} have no requirements and count as 0%); the goal is {:.0}%",
        c.judged_percent,
        c.projects,
        c.projects.saturating_sub(c.projects_with_requirements),
        c.warn_below,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job_lights::{LIVE_CHECKS, lookup};
    use crate::lights::run_light;

    const NOW: &str = "2026-12-29T12:00:00Z";
    const DAILY: Option<u64> = Some(LATE);

    fn now() -> u64 {
        parse_time(NOW).unwrap_or_default()
    }

    /// Results made `at` with a live check run at `checked`.
    fn results(at: &str, percent: f64, checked: &str, second: &str) -> String {
        let eval = |name: &str, stage: &str, status: &str, at: &str| {
            format!(
                r#"{{"eval":"{name}","stage":"{stage}","runs":[{{"status":"{status}","at":"{at}"}}]}}"#
            )
        };
        let evals = [
            eval("home", "observe", "pass", checked),
            eval("menu", "observe", second, checked),
            // Gone since: only in an earlier run.
            eval("old", "observe", "fail", "2026-12-20T09:25:00Z"),
            eval("home", "cd", "fail", "2026-12-29T11:59:00Z"),
        ]
        .join(",");
        format!(
            r#"{{"generated_at":"{at}","coverage":{{"projects":45,"projects_with_requirements":27,
              "percent":17.9,"musts_percent":25.4,"judged_percent":{percent},"warn_below":80.0,"warning":true}},
              "projects":[{{"project":"cookbook","requirements":[{{"requirement":"COOK-001","title":"t",
                "priority":"must","verdict":"met","evals":[{evals}]}}]}}]}}"#
        )
    }

    fn posted(at: &str) -> Lookup {
        Lookup::Found(Some(Run {
            conclusion: Some("failure".into()),
            updated_at: at.into(),
            html_url: "https://e.x/runs/1".into(),
            detail: Some("21.2% posted".into()),
        }))
    }

    fn live(json: String) -> (Health, String, bool) {
        run_light(&lookup(LIVE_CHECKS, Ok(Some(json))), DAILY, now())
    }

    #[test]
    fn a_good_run_is_green_and_a_failing_site_amber() {
        let made = |second| live(results(NOW, 23.4, "2026-12-29T09:25:03.123456789Z", second));
        assert_eq!(
            made("pass"),
            (
                Health::Green,
                "all 2 live checks passed, checked 2 hours ago".into(),
                false
            )
        );
        assert_eq!(
            made("fail"),
            (
                Health::Amber,
                "1 of 2 live checks failed: cookbook menu, checked 2 hours ago".into(),
                false
            )
        );
        assert_eq!(made("skip").0, Health::Green);
    }

    #[test]
    fn two_days_without_a_good_run_is_no_report() {
        // The results are new each time: only the live checks stopped.
        let (light, _, missing) = live(results(NOW, 21.2, "2026-12-27T12:00:00Z", "pass"));
        assert_eq!((light, missing), (Health::Green, false));
        let (light, why, missing) = live(results(NOW, 21.2, "2026-12-27T09:25:00Z", "pass"));
        assert_eq!((light, missing), (Health::Red, true));
        assert!(why.starts_with("no report for 2 days"), "{why}");
        let never = results(NOW, 21.2, NOW, "pass").replace("observe", "ci");
        let (light, why, missing) = live(never);
        assert_eq!((light, missing), (Health::Red, true));
        assert!(why.contains("no good run"), "{why}");
    }

    #[test]
    fn coverage_counts_the_live_checks_even_after_ci_posts() {
        let ours = Ok(Some(results(
            "2026-12-29T06:05:00.5Z",
            23.4,
            "2026-12-29T09:25:00Z",
            "pass",
        )));
        for ci in [
            posted("2026-12-29T01:00:00Z"),
            posted("2026-12-29T11:00:00Z"),
            Lookup::Found(None),
            Lookup::Failed("no database".into()),
        ] {
            let (light, why, missing) = run_light(&coverage(ci, &ours, now()), None, now());
            assert_eq!((light, missing), (Health::Red, false));
            assert_eq!(
                why,
                "23.4% of what must work is proven in production (with the daily live checks), averaged over 45 projects (18 have no requirements and count as 0%); the goal is 80%, as of 5 hours ago"
            );
        }
    }

    #[test]
    fn coverage_says_when_the_live_checks_stopped() {
        let ours = Ok(Some(results(NOW, 21.2, "2026-12-26T09:25:00Z", "pass")));
        let (_, why, _) = run_light(&coverage(Lookup::Found(None), &ours, now()), None, now());
        assert!(why.contains("(without the daily live checks"), "{why}");
    }

    #[test]
    fn coverage_falls_back_to_what_ci_posted() {
        let ci = posted("2026-12-29T01:00:00Z");
        let stopped = results("2026-12-26T00:05:00Z", 23.4, "2026-12-25T09:25:00Z", "pass");
        for answer in [
            Err("no binding".to_owned()),
            Ok(None),
            Ok(Some("{}".to_owned())),
            Ok(Some(results("soon", 23.4, NOW, "pass"))),
            Ok(Some(stopped.clone())),
        ] {
            assert_eq!(coverage(ci.clone(), &answer, now()), ci);
        }
        // Old, but newer than what CI posted.
        let older = posted("2026-12-25T00:00:00Z");
        assert_ne!(coverage(older.clone(), &Ok(Some(stopped)), now()), older);
    }

    #[test]
    fn coverage_has_the_badges_colours() {
        let light = |percent| {
            let ours = Ok(Some(results(NOW, percent, NOW, "pass")));
            run_light(&coverage(Lookup::Found(None), &ours, now()), None, now()).0
        };
        assert_eq!(light(80.0), Health::Green);
        assert_eq!(light(60.0), Health::Amber);
        assert_eq!(light(59.9), Health::Red);
    }
}
