//! The two piles evals are counted in (evals decision 0002): what a machine
//! checks before a release, and what only a person can check in production.
//! Each has its own light in pane.
//!
//! The automated pile is every eval with the `ci` stage. The human pile is
//! every `human-check` eval, whose answers live on `main`. The daily live
//! checks are in neither: they have a light of their own.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::evals::{Eval, Kind, Stage};
use crate::requirements::{Priority, Requirement};
use crate::results::{EvalResult, ResultStatus};
use crate::settings::{DueReason, due_checks};
use crate::verdict::HumanChecks;

/// Both piles, over every project.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Piles {
    pub automated: Automated,
    pub human: Human,
}

/// The evals a machine runs before a release.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Automated {
    pub evals: usize,
    /// Evals whose newest result passed.
    pub passing: usize,
    /// `<project> <eval>` for each whose newest result failed or errored, and
    /// `<project>` for one whose files can't be read.
    pub failing: Vec<String>,
    /// `<project> <eval>` for each with no result yet.
    pub never_run: Vec<String>,
    /// Active `must` requirements.
    pub musts: usize,
    /// Musts with at least one passing eval in this pile.
    pub musts_checked: usize,
}

/// The production checks only a person can do.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Human {
    pub evals: usize,
    /// `<project> <eval>` for each never checked, or due again.
    pub due: Vec<String>,
    /// `<project> <eval>` for each a person last answered "not ok".
    pub not_ok: Vec<String>,
}

impl Piles {
    /// Counts one project. `results` holds that project's results only.
    pub fn add(
        &mut self,
        project: &str,
        (requirements, evals): (&[Requirement], &[Eval]),
        results: &[EvalResult],
        checks: HumanChecks<'_>,
        now: DateTime<Utc>,
    ) {
        let active: Vec<&Requirement> = requirements.iter().filter(|r| r.is_active()).collect();
        let mut proven: Vec<&str> = Vec::new();
        let counted = |e: &&Eval| active.iter().any(|r| r.id == e.requirement);
        for eval in evals.iter().filter(counted) {
            let name = format!("{project} {}", eval.id);
            if let Kind::HumanCheck { setting } = &eval.kind {
                self.human.add(name, setting, checks, now);
            } else if eval.stages.contains(&Stage::Ci)
                && self.automated.add(name, newest_ci(eval, results))
            {
                proven.push(&eval.requirement);
            }
        }
        for must in active.iter().filter(|r| r.priority == Priority::Must) {
            self.automated.musts += 1;
            self.automated.musts_checked += usize::from(proven.contains(&must.id.as_str()));
        }
    }

    /// Counts a project whose files can't be read as failing, so a broken
    /// file never looks better than a failing eval (EVL-009).
    pub fn add_unreadable(&mut self, project: &str) {
        self.automated.failing.push(project.to_owned());
    }
}

/// The eval's newest `ci` result that ran.
fn newest_ci(eval: &Eval, results: &[EvalResult]) -> Option<ResultStatus> {
    results
        .iter()
        .filter(|r| r.eval == eval.id && r.requirement == eval.requirement)
        .filter(|r| r.stage == Stage::Ci && r.status != ResultStatus::Skip)
        .max_by_key(|r| r.at)
        .map(|r| r.status)
}

impl Automated {
    /// Counts one eval, and says whether it passes.
    fn add(&mut self, name: String, newest: Option<ResultStatus>) -> bool {
        self.evals += 1;
        match newest {
            Some(ResultStatus::Pass) => self.passing += 1,
            Some(_) => self.failing.push(name),
            None => self.never_run.push(name),
        }
        newest == Some(ResultStatus::Pass)
    }
}

impl Human {
    fn add(&mut self, name: String, setting: &str, checks: HumanChecks<'_>, now: DateTime<Utc>) {
        self.evals += 1;
        // A setting the manifest doesn't list can't be answered (EVL-001), so
        // it is due rather than fine.
        if !checks.settings.iter().any(|s| s.id == setting) {
            self.due.push(name);
            return;
        }
        let due = due_checks(checks.settings, checks.answers, now);
        match due.iter().find(|d| d.setting.id == setting) {
            Some(check) if check.reason == DueReason::Failed => self.not_ok.push(name),
            Some(_) => self.due.push(name),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_evals, parse_requirements, parse_settings};

    const REQUIREMENTS: &str = "# Cookbook requirements

## COOK-001: Readable on a phone

- Priority: must
- Why: w
- Accept: a

## COOK-002: Free to run

- Priority: must
- Why: w
- Accept: a

## COOK-003: Dropped

- Priority: must
- Why: w
- Accept: a
- Status: retired (2026-12-01, not needed)
";

    const EVALS: &str = r#"prefix = "COOK"

[[eval]]
id = "layout"
requirement = "COOK-001"
stages = ["ci", "cd"]
kind = "playwright"

[[eval]]
id = "text-size"
requirement = "COOK-001"
stages = ["ci"]
kind = "cargo"

[[eval]]
id = "live"
requirement = "COOK-002"
stages = ["cd"]
kind = "http"
path = "/"
body_contains = "Cookbook"

[[eval]]
id = "billing"
requirement = "COOK-002"
stages = ["human"]
kind = "human-check"
setting = "plan"
"#;

    const SETTINGS: &str = r#"
[[setting]]
id = "plan"
vendor = "V"
where = "Billing"
expect = "Free."
why = "Money."
every = "30d"
"#;

    fn ok<T, E: std::fmt::Debug>(read: Result<T, E>) -> T {
        match read {
            Ok(value) => value,
            Err(e) => panic!("{e:?}"),
        }
    }

    fn time(text: &str) -> DateTime<Utc> {
        ok(text.parse())
    }

    fn result(eval: &str, stage: &str, status: &str, day: u32) -> EvalResult {
        let line = format!(
            r#"{{"project":"cookbook","requirement":"COOK-001","eval":"{eval}","stage":"{stage}","kind":"cargo","commit":"abc","status":"{status}","at":"2026-12-{day:02}T00:00:00Z","by":"ci"}}"#
        );
        ok(serde_json::from_str(&line))
    }

    fn piles(results: &[EvalResult], answer: Option<(&str, &str)>) -> Piles {
        let (requirements, errors) = parse_requirements(REQUIREMENTS);
        assert!(errors.is_empty(), "{errors:?}");
        let evals = ok(parse_evals(EVALS)).evals;
        let settings = ok(parse_settings(SETTINGS));
        let answers: Vec<_> = answer
            .map(|(status, at)| {
                let line = format!(
                    r#"{{"setting":"plan","status":"{status}","note":"n","at":"{at}","by":"jim"}}"#
                );
                ok(serde_json::from_str(&line))
            })
            .into_iter()
            .collect();
        let checks = HumanChecks {
            settings: &settings,
            answers: &answers,
        };
        let mut piles = Piles::default();
        let now = time("2026-12-29T00:00:00Z");
        piles.add("cookbook", (&requirements, &evals), results, checks, now);
        piles
    }

    #[test]
    fn only_ci_results_count_for_the_automated_pile() {
        let made = piles(
            &[
                result("layout", "ci", "pass", 20),
                // Failing live is the Live checks light's to say.
                result("layout", "cd", "fail", 21),
            ],
            None,
        );
        let automated = made.automated;
        assert_eq!((automated.evals, automated.passing), (2, 1));
        assert!(automated.failing.is_empty());
        assert_eq!(automated.never_run, ["cookbook text-size"]);
        // COOK-002 has only a live and a human eval; COOK-003 is retired.
        assert_eq!((automated.musts, automated.musts_checked), (2, 1));
    }

    #[test]
    fn the_newest_result_decides_and_a_skip_is_no_result() {
        let failing = |rows: &[EvalResult]| piles(rows, None).automated.failing;
        let failed = result("layout", "ci", "fail", 20);
        let passed = result("layout", "ci", "pass", 21);
        assert!(failing(&[passed.clone(), failed.clone()]).is_empty());
        assert_eq!(
            failing(&[failed, result("layout", "ci", "skip", 22)]),
            ["cookbook layout"]
        );
        assert_eq!(
            failing(&[passed, result("layout", "ci", "error", 22)]),
            ["cookbook layout"]
        );
    }

    #[test]
    fn a_human_check_waits_until_it_is_answered_and_again_when_due() {
        let human = |answer| piles(&[], answer).human;
        assert_eq!(human(None).due, ["cookbook billing"]);
        let fine = human(Some(("pass", "2026-12-20T00:00:00Z")));
        assert_eq!((fine.evals, fine.due.len(), fine.not_ok.len()), (1, 0, 0));
        let again = human(Some(("pass", "2026-11-20T00:00:00Z")));
        assert_eq!(again.due, ["cookbook billing"]);
        let wrong = human(Some(("fail", "2026-12-20T00:00:00Z")));
        assert_eq!(wrong.not_ok, ["cookbook billing"]);
        assert!(wrong.due.is_empty());
    }

    #[test]
    fn a_check_nobody_can_answer_is_due() {
        let (requirements, _) = parse_requirements(REQUIREMENTS);
        let evals = ok(parse_evals(EVALS)).evals;
        let mut made = Piles::default();
        let now = time("2026-12-29T00:00:00Z");
        let files = (&requirements[..], &evals[..]);
        made.add("cookbook", files, &[], HumanChecks::default(), now);
        assert_eq!(made.human.due, ["cookbook billing"]);
    }

    #[test]
    fn a_project_that_cant_be_read_is_failing() {
        let mut made = Piles::default();
        made.add_unreadable("pane");
        assert_eq!(made.automated.failing, ["pane"]);
    }
}
