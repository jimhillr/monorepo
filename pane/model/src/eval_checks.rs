//! What the job runner's eval results (`reports/requirements.json`,
//! `operate/job_runner`) say to three lights: **Automated evals**, whether
//! what runs before a release passes, **Human evals**, whether a production
//! check waits for a person (evals decision 0002), and **Live checks**,
//! whether the daily checks of the live sites run and pass. No I/O.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Health;
use crate::job_lights::named;
use crate::lights::Lookup;
use crate::requirements::{EvalRun, ProjectRequirements, RunStatus};

/// The stage the daily live checks' results are stored under.
const OBSERVE: &str = "observe";

/// `requirements.json`: a `verdicts.json` with every eval's newest runs.
#[derive(Deserialize)]
pub(crate) struct Results {
    generated_at: String,
    coverage: Coverage,
    #[serde(default)]
    piles: Option<Piles>,
    projects: Vec<ProjectRequirements>,
}

/// The repo's eval coverage (`evals/cli/src/coverage.rs`, `RepoCoverage`).
#[derive(Deserialize)]
struct Coverage {
    musts_percent: Option<f64>,
}

/// The two piles (`evals/model/src/piles.rs`).
#[derive(Deserialize)]
struct Piles {
    automated: Automated,
    human: Human,
}

#[derive(Deserialize)]
struct Automated {
    passing: usize,
    failing: Vec<String>,
    never_run: Vec<String>,
    musts: usize,
    musts_checked: usize,
}

#[derive(Deserialize)]
struct Human {
    evals: usize,
    due: Vec<String>,
    not_ok: Vec<String>,
}

/// Said until the job runner's first results since the piles were added.
const NO_PILES: &str = "no report: the eval results don't list the two piles yet";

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

/// The **Automated evals** light: green when every eval that has run before a
/// release passes, whatever share of the musts that is (evals decision 0002).
/// The words say how much they leave out.
pub(crate) fn automated(results: &Results) -> Lookup {
    let Some(piles) = &results.piles else {
        return Lookup::NoAnswer(NO_PILES.into());
    };
    let pile = &piles.automated;
    let failing = pile.failing.len();
    let ran = pile.passing + failing;
    let (light, said) = if ran == 0 {
        return Lookup::NoAnswer("no report: no automated eval has a result".into());
    } else if failing == 0 {
        (Health::Green, format!("all {ran} automated evals pass"))
    } else {
        let named = named(pile.failing.iter());
        (
            Health::Red,
            format!("{failing} of {ran} automated evals failing: {named}"),
        )
    };
    let never = match pile.never_run.len() {
        0 => String::new(),
        n => format!(", {n} have no result yet"),
    };
    let live = results
        .coverage
        .musts_percent
        .map_or_else(String::new, |p| format!("; {p}% proven in production"));
    Lookup::Reported {
        light,
        reason: format!(
            "{said}{never}. {} of {} musts have a passing one{live}",
            pile.musts_checked, pile.musts
        ),
        at: results.generated_at.clone(),
    }
}

/// The **Human evals** light: yellow while a production check waits for a
/// person, red when a person's last answer was "not ok".
pub(crate) fn human(results: &Results) -> Lookup {
    let Some(piles) = &results.piles else {
        return Lookup::NoAnswer(NO_PILES.into());
    };
    let pile = &piles.human;
    let (light, reason) = if !pile.not_ok.is_empty() {
        let named = named(pile.not_ok.iter());
        (Health::Red, format!("a person said not ok: {named}"))
    } else if !pile.due.is_empty() {
        let (waiting, all) = (pile.due.len(), pile.evals);
        let named = named(pile.due.iter());
        (
            Health::Amber,
            format!("{waiting} of {all} human evals wait for a person: {named}"),
        )
    } else {
        let all = pile.evals;
        (Health::Green, format!("none of {all} human evals waiting"))
    };
    Lookup::Reported {
        light,
        reason,
        at: results.generated_at.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job_lights::{AUTOMATED_EVALS, HUMAN_EVALS, LIVE_CHECKS, lookup};
    use crate::job_reports::LATE;
    use crate::lights::{parse_time, run_light};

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

    /// Results with `piles` as the evals command writes them.
    fn with_piles(automated: &str, human: &str) -> String {
        results(NOW, 23.4, NOW, "pass").replacen(
            '{',
            &format!(r#"{{"piles":{{"automated":{automated},"human":{human}}},"#),
            1,
        )
    }

    fn light(job: &str, json: String) -> (Health, String, bool) {
        run_light(&lookup(job, Ok(Some(json))), DAILY, now())
    }

    const NONE_WAIT: &str = r#"{"evals":5,"due":[],"not_ok":[]}"#;

    fn automated_pile(passing: usize, failing: &str, never_run: &str) -> String {
        format!(
            r#"{{"evals":9,"passing":{passing},"failing":{failing},"never_run":{never_run},"musts":220,"musts_checked":158}}"#
        )
    }

    #[test]
    fn passing_automated_evals_are_green_whatever_they_leave_out() {
        let pile = automated_pile(7, "[]", r#"["pay a","pay b"]"#);
        assert_eq!(
            light(AUTOMATED_EVALS, with_piles(&pile, NONE_WAIT)),
            (
                Health::Green,
                "all 7 automated evals pass, 2 have no result yet. 158 of 220 musts have a passing one; 25.4% proven in production, checked 0 minutes ago".into(),
                false
            )
        );
    }

    #[test]
    fn a_failing_automated_eval_is_red_and_named() {
        let pile = automated_pile(7, r#"["bogan first-listing"]"#, "[]");
        let (health, why, missing) = light(AUTOMATED_EVALS, with_piles(&pile, NONE_WAIT));
        assert_eq!((health, missing), (Health::Red, false));
        assert!(
            why.starts_with("1 of 8 automated evals failing: bogan first-listing."),
            "{why}"
        );
    }

    #[test]
    fn no_automated_result_or_no_piles_is_no_report() {
        let empty = with_piles(&automated_pile(0, "[]", r#"["pay a"]"#), NONE_WAIT);
        let old = results(NOW, 23.4, NOW, "pass");
        for (job, json) in [
            (AUTOMATED_EVALS, empty),
            (AUTOMATED_EVALS, old.clone()),
            (HUMAN_EVALS, old),
        ] {
            let (health, why, missing) = light(job, json);
            assert_eq!((health, missing), (Health::Red, true), "{why}");
        }
    }

    #[test]
    fn human_evals_have_their_own_light() {
        let human = |due: &str, not_ok: &str| {
            let pile = format!(r#"{{"evals":5,"due":{due},"not_ok":{not_ok}}}"#);
            let (health, why, _) = light(
                HUMAN_EVALS,
                with_piles(&automated_pile(7, r#"["bogan x"]"#, "[]"), &pile),
            );
            (health, why)
        };
        // A failing automated eval never colours it.
        assert_eq!(human("[]", "[]").0, Health::Green);
        let (health, why) = human(r#"["homer plan"]"#, "[]");
        assert_eq!(health, Health::Amber);
        assert!(
            why.starts_with("1 of 5 human evals wait for a person: homer plan"),
            "{why}"
        );
        let (health, why) = human(r#"["homer plan"]"#, r#"["secrets key"]"#);
        assert_eq!(health, Health::Red);
        assert!(why.contains("secrets key"), "{why}");
    }
}
