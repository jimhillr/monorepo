//! The verdict and the Markdown run summary.

use std::fmt::Write as _;

use super::kani::{Proof, TIME_BOX};

/// What happened to one listed crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub path: String,
    /// Harnesses in its sources: every one must have a proof below.
    pub harnesses: usize,
    pub proofs: Result<Vec<Proof>, String>,
}

impl Outcome {
    /// Why the crate isn't proven; empty when it is, or has no harness.
    fn problems(&self) -> Vec<String> {
        let proofs = match &self.proofs {
            Ok(proofs) => proofs,
            Err(e) => return vec![format!("{}: {e}", self.path)],
        };
        let mut out: Vec<String> = proofs
            .iter()
            .filter(|p| !p.proven)
            .map(|p| {
                format!(
                    "{}: `{}` isn't proven (a counterexample, or over {TIME_BOX})",
                    self.path, p.harness
                )
            })
            .collect();
        if proofs.len() != self.harnesses {
            out.push(format!(
                "{}: {} harnesses in its sources, but Kani ran {}",
                self.path,
                self.harnesses,
                proofs.len()
            ));
        }
        out
    }
}

fn problems(outcomes: &[Outcome], unlisted: &[String]) -> Vec<String> {
    let mut out: Vec<String> = outcomes.iter().flat_map(Outcome::problems).collect();
    out.extend(unlisted.iter().map(|f| {
        format!("FV-001: {f} has a harness, but no docs/verification.toml lists its crate")
    }));
    if outcomes.iter().all(|o| o.harnesses == 0) {
        out.push("no listed crate has a harness, so nothing was proven".to_string());
    }
    out
}

pub fn passed(outcomes: &[Outcome], unlisted: &[String]) -> bool {
    problems(outcomes, unlisted).is_empty()
}

pub fn summary(outcomes: &[Outcome], unlisted: &[String]) -> String {
    let mut out = String::from(
        "### Formal verification\n\n| Crate | Harnesses | Proven | Slowest |\n| --- | --- | --- | --- |\n",
    );
    for o in outcomes.iter().filter(|o| o.harnesses > 0) {
        let proofs = o.proofs.as_deref().unwrap_or_default();
        let proven = proofs.iter().filter(|p| p.proven).count();
        let slowest = proofs.iter().map(|p| p.millis).max().unwrap_or_default();
        let _ = writeln!(
            out,
            "| `{}` | {} | {proven} | {} s |",
            o.path,
            o.harnesses,
            slowest.div_ceil(1000)
        );
    }
    let bare: Vec<String> = outcomes
        .iter()
        .filter(|o| o.harnesses == 0)
        .map(|o| format!("`{}`", o.path))
        .collect();
    if !bare.is_empty() {
        let _ = writeln!(
            out,
            "\nRisk-critical, with no proof yet: {}.",
            bare.join(", ")
        );
    }
    let problems = problems(outcomes, unlisted);
    if problems.is_empty() {
        out.push_str("\nEvery harness is proven.\n");
    } else {
        out.push_str("\nNot proven:\n\n");
        for p in problems {
            let _ = writeln!(out, "- {p}");
        }
    }
    out
}
