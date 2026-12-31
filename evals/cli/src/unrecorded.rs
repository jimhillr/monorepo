//! What the results can't show after a deploy: a live test that failed with
//! no eval to record it, and live tests that never ran. Jim, 2026-12-31:
//! turn the deploy red "when a live test fails and nothing records it",
//! also when the tests can't run. A failure that an eval records is left to
//! that eval: `--fail-on-must` decides on it.

use evals_model::{EvalsFile, Kind, Stage};

use crate::reports::{Outcome, TestCase};
use crate::run::{Reports, has_match};

/// A kind of live test the deploy ran, for `--live`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Live {
    /// The Playwright `@smoke` tests (`SMOKE_DIR`).
    Playwright,
    /// The ignored Rust tests in `tests/live.rs` (`LIVE_TESTS_DIR`).
    Cargo,
}

/// One line for each kind in `live` whose tests didn't run, and for each of
/// its failed tests that belongs to no eval of `stage`. `errors` are the
/// Playwright run's own, outside any test.
pub fn unrecorded(
    file: &EvalsFile,
    reports: &Reports,
    stage: Stage,
    live: &[Live],
    errors: &[String],
) -> Vec<String> {
    let mut lines = Vec::new();
    for kind in live {
        let (name, cases) = match kind {
            Live::Playwright => ("Playwright", reports.playwright.as_deref()),
            Live::Cargo => ("Rust", reports.cargo.as_deref()),
        };
        if *kind == Live::Playwright {
            lines.extend(
                errors
                    .iter()
                    .map(|e| format!("the live Playwright run broke: {e}")),
            );
        }
        let cases = cases.unwrap_or_default();
        if cases.is_empty() {
            lines.push(format!("the live {name} tests didn't run"));
        }
        for case in cases.iter().filter(|c| c.outcome == Outcome::Failed) {
            if !recorded(file, stage, *kind, case) {
                lines.push(format!(
                    "a live test failed and no {} eval records it: {}",
                    stage.as_str(),
                    case.name
                ));
            }
        }
    }
    lines
}

fn recorded(file: &EvalsFile, stage: Stage, live: Live, case: &TestCase) -> bool {
    file.evals
        .iter()
        .filter(|e| e.stages.contains(&stage))
        .filter(|e| match live {
            Live::Playwright => matches!(e.kind, Kind::Playwright { .. }),
            Live::Cargo => matches!(e.kind, Kind::Cargo { .. }),
        })
        .any(|e| has_match(e, Some(std::slice::from_ref(case))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use evals_model::parse_evals;

    const EVALS: &str = r#"
prefix = "COOK"

[[eval]]
id = "layout"
requirement = "COOK-001"
stages = ["ci", "cd"]
kind = "playwright"

[[eval]]
id = "search"
requirement = "COOK-002"
stages = ["ci"]
kind = "playwright"

[[eval]]
id = "live"
requirement = "COOK-003"
stages = ["cd"]
kind = "cargo"
"#;

    fn case(name: &str, outcome: Outcome) -> TestCase {
        TestCase {
            name: name.into(),
            outcome,
        }
    }

    fn check(reports: &Reports, live: &[Live], errors: &[String]) -> Vec<String> {
        let file = parse_evals(EVALS).unwrap();
        unrecorded(&file, reports, Stage::Cd, live, errors)
    }

    fn playwright(cases: Vec<TestCase>) -> Reports {
        Reports {
            playwright: Some(cases),
            ..Reports::default()
        }
    }

    #[test]
    fn a_failure_an_eval_records_is_left_to_the_eval() {
        let reports = playwright(vec![case("layout @smoke @req:COOK-001", Outcome::Failed)]);
        assert!(check(&reports, &[Live::Playwright], &[]).is_empty());
    }

    #[test]
    fn a_failure_no_eval_of_the_stage_records_is_listed() {
        let reports = playwright(vec![
            case("opens @smoke", Outcome::Failed),
            case("search @smoke @req:COOK-002", Outcome::Failed),
            case("fine @smoke", Outcome::Passed),
            case("later @smoke", Outcome::Skipped),
        ]);
        let lines = check(&reports, &[Live::Playwright], &[]);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].ends_with("no cd eval records it: opens @smoke"));
        assert!(
            lines[1].contains("COOK-002"),
            "a ci-only eval doesn't count"
        );
    }

    #[test]
    fn tests_that_never_ran_are_listed() {
        let missing = check(&Reports::default(), &[Live::Playwright, Live::Cargo], &[]);
        assert_eq!(
            missing,
            [
                "the live Playwright tests didn't run",
                "the live Rust tests didn't run"
            ]
        );
        assert_eq!(
            check(&playwright(vec![]), &[Live::Playwright], &[]).len(),
            1
        );
    }

    #[test]
    fn an_error_outside_any_test_is_listed() {
        let reports = playwright(vec![case("a @req:COOK-001", Outcome::Passed)]);
        let lines = check(&reports, &[Live::Playwright], &["no browser".into()]);
        assert_eq!(lines, ["the live Playwright run broke: no browser"]);
    }

    #[test]
    fn rust_live_tests_match_cargo_evals_only() {
        let reports = Reports {
            cargo: Some(vec![
                case("cook_003_answers", Outcome::Failed),
                case("has_an_icon", Outcome::Failed),
            ]),
            ..Reports::default()
        };
        let lines = check(&reports, &[Live::Cargo], &[]);
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert!(lines[0].ends_with("has_an_icon"));
    }

    #[test]
    fn a_deploy_with_no_live_tests_expects_none() {
        assert!(check(&Reports::default(), &[], &[]).is_empty());
    }
}
