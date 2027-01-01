//! The ground truth for every clinching answer (decision 0026, point 6):
//! what the calculator publishes, held against what the finishes show.
//!
//! - [`places`]: where every team ends in a finish, from the standings code
//!   alone.
//! - [`finish`]: playing finishes, one or all of them.
//! - [`promise`]: what the published answers promise, in the page's words.
//! - [`every`]: every finish of a season's last week, or of a made-up short
//!   season, against every promise.
//! - [`lemmas`]: the facts the proofs rest on, tested on the same finishes.
//! - [`drawn`]: random finishes, for the weeks with too many to list.
//! - [`forward`]: real seasons played on to their real end.
//! - [`numbers`]: why each magic number isn't lower, counted.
//! - [`score`]: how many games a version of the picks proves, and
//!   [`sides`], whether each of those answers is right.
//! - [`scorecard`]: a version's score as files, and two of them compared.
//! - [`run`]: the long runs, for the `clinch-truth` command.
//! - [`seasons`]: the seasons all of them use.
//!
//! Nothing here ships. The calculator is `bear_down/clinch`.

pub mod drawn;
pub mod every;
pub mod finish;
pub mod forward;
pub mod lemmas;
pub mod numbers;
pub mod places;
pub mod promise;
pub mod run;
pub mod score;
#[cfg(test)]
mod score_tests;
pub mod scorecard;
pub mod seasons;
pub mod sides;
#[cfg(test)]
mod tests;
