//! `GET /v1/health`: how Blue Eel is doing, for the runway bar at the top
//! of its pages (`design_system` decision 0004, amendment of 2026-12-24).
//! Jim, 2026-12-24: "The runway bar data should definitely be supplied by
//! an API not a json."
//!
//! Only Blue Eel's own pages get it (`site-only`, cost decision 0005): the
//! caller must be signed in, and everyone signed in gets the same answer.
//! It says nothing about the caller, and it leaves out the months of runway
//! and the names of the meters
//! ([`HealthReport::api_body`]).

use design_system_health::HealthReport;

use crate::api::ApiResponse;

pub use design_system_health::HEALTH_PATH as PATH;

/// The variable that holds the report `cost health` made for this deploy
/// (`cost/docs/health.md`). Empty in `wrangler.toml`; the deploy fills it.
pub const VAR: &str = "HEALTH_REPORT";

/// What the bar gets for `report` at `now` (seconds since 1970). A missing,
/// broken or old report is a 200 that says `unknown`, since the Worker is
/// fine and only the level isn't known.
#[must_use]
pub fn answer(report: &str, now: u64) -> ApiResponse {
    ApiResponse {
        status: 200,
        body: HealthReport::api_body(report, i64::try_from(now).unwrap_or(i64::MAX)),
    }
}

#[cfg(test)]
mod tests {
    use super::{VAR, answer};

    const REPORT: &str = r#"{"product":"sparkhill","level":"critical","mode":"normal",
        "money":{"level":"critical","status":"out","months":0.0},"capacity":[],
        "override":null,"as_of":"2026-12-24T02:40:00Z"}"#;
    /// 2026-12-24T03:00:00Z.
    const NOW: u64 = 1_798_081_200;

    #[test]
    fn it_answers_the_levels_and_leaves_the_money_details_out() {
        let answer = answer(REPORT, NOW);
        assert_eq!(answer.status, 200);
        assert_eq!(
            answer.body,
            r#"{"level":"critical","mode":"normal","money":{"level":"critical"},"capacity":[{"level":"unknown"}],"as_of":"2026-12-24T02:40:00Z"}"#
        );
    }

    #[test]
    fn without_a_fresh_report_it_says_it_does_not_know() {
        let unknown = r#"{"level":"unknown","mode":"normal"}"#;
        for (report, now) in [("", NOW), ("{", NOW), (REPORT, NOW + 4 * 86_400)] {
            let answer = answer(report, now);
            assert_eq!((answer.status, answer.body.as_str()), (200, unknown));
        }
    }

    #[test]
    fn the_deploy_fills_the_variable_this_reads() {
        let wrangler = include_str!("../wrangler.toml");
        assert!(wrangler.contains(&format!("\n{VAR} = \"\"\n")));
    }
}
