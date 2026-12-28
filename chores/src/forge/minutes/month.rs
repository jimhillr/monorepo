//! `chores forge minutes --month`: the CI minutes GitLab has counted since
//! the 1st (UTC), today included, against its budget in
//! `forge/ci-budgets.toml`, so an agent can tell whether one more MR may
//! open there ("One forge per pull request" in
//! `standards/docs/pull-requests.md`). GitLab shows a namespace's own usage
//! only to its owner, so the jobs are added up instead.

use anyhow::{Context, Result};
use serde::Serialize;

use super::JobRun;
use super::stats::Budgets;
use super::time::{civil, epoch};

/// GitLab's minutes this month.
#[derive(Debug, Serialize)]
pub struct Month {
    /// The 1st, as `YYYY-MM-DD`.
    pub since: String,
    /// The next 1st, when GitLab's count starts again.
    pub resets: String,
    pub jobs: usize,
    pub used_minutes: f64,
    /// Where we stop opening MRs, below GitLab's own free limit.
    pub budget_minutes: f64,
    pub left_minutes: f64,
    /// Whether one more MR may open there.
    pub one_more_fits: bool,
}

/// The first day of the month `day` is in, and of the month after it, as
/// days since 1970.
pub fn bounds(day: i64) -> (i64, i64) {
    let is_first = |d: &i64| civil(*d).ends_with("-01");
    let first = (day - 30..=day).rev().find(is_first).unwrap_or(day);
    let next = (first + 28..=first + 31)
        .find(is_first)
        .unwrap_or(first + 31);
    (first, next)
}

/// Adds up the jobs that started in the month `today` is in. A missing
/// budget is an error: with nothing to compare, "one more fits" would be a
/// guess.
pub fn month(today: i64, jobs: &[JobRun], budgets: &Budgets) -> Result<Month> {
    let budget = budgets
        .forge
        .get("gitlab")
        .with_context(|| format!("{} has no [forge.gitlab] monthly_minutes", super::BUDGETS))?
        .monthly_minutes;
    let (first, next) = bounds(today);
    let mine: Vec<f64> = jobs
        .iter()
        .filter(|j| epoch(&j.started).is_some_and(|e| (first * 86_400..next * 86_400).contains(&e)))
        .map(|j| j.billed_minutes)
        .collect();
    let used: f64 = mine.iter().sum();
    Ok(Month {
        since: civil(first),
        resets: civil(next),
        jobs: mine.len(),
        used_minutes: used,
        budget_minutes: budget,
        left_minutes: (budget - used).max(0.0),
        one_more_fits: used < budget,
    })
}

impl Month {
    pub fn line(&self) -> String {
        let answer = if self.one_more_fits {
            "one more MR fits".to_string()
        } else {
            format!("don't open another MR there before {}", self.resets)
        };
        // Tenths, so 299.6 never reads as "300 of 300, one more fits".
        format!(
            "gitlab: {:.1} of {:.0} CI minutes used since {} (UTC), {:.1} left; {answer}\n",
            self.used_minutes, self.budget_minutes, self.since, self.left_minutes
        )
    }
}
