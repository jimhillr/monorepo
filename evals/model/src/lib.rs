//! Types, parsers and verdict rules for the eval engine.
//!
//! The formats are defined in `standards/docs/evals.md` and the verdict rules
//! in `evals/docs/plans/2026-11-eval-engine.md`. This crate does no I/O:
//! callers read the files and pass their text in, so pane can run the same
//! rules on the same data.

mod before;
mod evals;
mod human_id;
mod ids;
mod load;
mod markdown;
mod piles;
mod project_requirements;
mod requirement_file;
mod requirements;
mod results;
mod rule;
mod settings;
mod verdict;

pub use before::Before;
pub use evals::{Eval, EvalsFile, Kind, METRIC_SOURCES, Stage, parse_evals};
pub use human_id::{free_human_task_id, human_task_id, read_human_task_id};
pub use ids::{is_kebab_case, parse_requirement_id, snake_case_id};
pub use load::{
    DEFAULT_DURATION_S, DEFAULT_RATES, Load, MAX_DURATION_S, MAX_RATE, Statuses, parse_duration_s,
};
pub use markdown::join_lines;
pub use piles::{Automated, Human, Piles};
pub use project_requirements::{OLD_REQUIREMENTS, ProjectRequirements, REQUIREMENTS_DIR};
pub use requirement_file::{RequirementFile, parse_requirement_file};
pub use requirements::{Priority, Requirement, Status, parse_requirements};
pub use results::{By, EvalResult, ResultStatus};
pub use rule::Rule;
pub use settings::{
    DueCheck, DueReason, Setting, SettingCheck, due_checks, human_issue_file,
    human_issue_file_name, human_issue_line, latest_check, parse_every, parse_settings,
};
pub use verdict::{HumanChecks, Thresholds, Verdict, VerdictReport, requirement_order, verdict};

/// A problem found while parsing a file, with the 1-based line it is on when
/// that is known.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}{message}", line.map(|l| format!("line {l}: ")).unwrap_or_default())]
pub struct ParseError {
    pub line: Option<usize>,
    pub message: String,
}

impl ParseError {
    pub(crate) fn at(line: usize, message: impl Into<String>) -> Self {
        Self {
            line: Some(line),
            message: message.into(),
        }
    }

    pub(crate) fn whole_file(message: impl Into<String>) -> Self {
        Self {
            line: None,
            message: message.into(),
        }
    }
}
