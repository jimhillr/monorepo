//! The scorecard's second part: how each check agrees with the domain
//! experts' labelled tracings in `tracing/tracings/*.jsonl` (`labelled.rs`).

use super::CHECKS;
use crate::labelled::LabelledTracing;
use crate::tracing_check::Path;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Every labelled tracing in `dir`'s `.jsonl` files, in file name order,
/// or the first line that doesn't parse.
pub fn read(dir: &str) -> Result<Vec<LabelledTracing>, String> {
    let mut files: Vec<_> = std::fs::read_dir(dir).map_or_else(
        |_| Vec::new(),
        |d| d.filter_map(Result::ok).map(|e| e.path()).collect(),
    );
    files.retain(|p| p.extension().is_some_and(|e| e == "jsonl"));
    files.sort();
    let mut out = Vec::new();
    for file in files {
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        for (n, line) in text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
        {
            let t: LabelledTracing = serde_json::from_str(line)
                .map_err(|e| format!("{} line {}: {e}", file.display(), n + 1))?;
            out.push(t);
        }
    }
    Ok(out)
}

/// One check's results on the labelled tracings.
#[derive(Default)]
struct Tally {
    agree: usize,
    /// Passed a tracing the experts call wrong.
    wrong_passes: usize,
    /// Missed a tracing the experts call right.
    wrong_misses: usize,
    /// By the experts' reason ("right" for right ones): (tracings, agreed).
    by_reason: BTreeMap<String, (usize, usize)>,
    /// Expressions with a disagreement.
    disagree_on: Vec<String>,
}

fn tally(tracings: &[LabelledTracing], check: &dyn crate::tracing_check::TracingCheck) -> Tally {
    let mut t = Tally::default();
    for tracing in tracings {
        let passed = serde_json::from_value::<Path>(tracing.recording.clone())
            .is_ok_and(|rec| check.verdict(&tracing.expression, &rec).passed());
        let right = tracing.is_right();
        let agreed = passed == right;
        let reason = tracing
            .reason
            .map_or("right", crate::labelled::Wrong::as_str)
            .to_string();
        let entry = t.by_reason.entry(reason).or_default();
        entry.0 += 1;
        if agreed {
            t.agree += 1;
            entry.1 += 1;
        } else {
            if passed {
                t.wrong_passes += 1;
            } else {
                t.wrong_misses += 1;
            }
            if !t.disagree_on.contains(&tracing.expression) {
                t.disagree_on.push(tracing.expression.clone());
            }
        }
    }
    t
}

/// The labelled section of the scorecard, as Markdown.
pub fn render(tracings: &[LabelledTracing]) -> String {
    let mut out = String::from(
        "## Labelled tracings\n\n\
         How each check agrees with tracings the domain experts drew and\n\
         labelled right or wrong (`tracing/tracings/`, whose README says how\n\
         they are added). A wrong pass is a tracing the experts call wrong\n\
         that the check passed; a wrong miss is one they call right that it\n\
         failed.\n\n\
         The tracings experts upload aren't here. They stay in Blue Eel's\n\
         database, and the experts' **Tracings** page counts how each check\n\
         agrees with them ([how to read it](user/experts.md#how-to-read-the-scorecard)).\n\n",
    );
    if tracings.is_empty() {
        out.push_str("No labelled tracings here yet.\n");
        return out;
    }
    out.push_str("| Check | Tracings | Agrees | Wrong passes | Wrong misses | Disagrees on |\n");
    out.push_str("| --- | --- | --- | --- | --- | --- |\n");
    let tallies: Vec<(&str, Tally)> = CHECKS
        .iter()
        .map(|c| (c.name, tally(tracings, c.check)))
        .collect();
    for (name, t) in &tallies {
        let mut on = t
            .disagree_on
            .iter()
            .take(12)
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        if t.disagree_on.len() > 12 {
            let _ = write!(on, " and {} more", t.disagree_on.len() - 12);
        }
        let _ = writeln!(
            out,
            "| {name} | {} | {} | {} | {} | {on} |",
            tracings.len(),
            t.agree,
            t.wrong_passes,
            t.wrong_misses
        );
    }
    out.push_str("\nBy the experts' label, how many tracings each check agreed with:\n\n");
    out.push_str("| Label | Tracings |");
    for (name, _) in &tallies {
        let _ = write!(out, " {name} agrees |");
    }
    out.push_str("\n| --- | --- |");
    out.push_str(&" --- |".repeat(tallies.len()));
    out.push('\n');
    let reasons: Vec<&String> = tallies
        .first()
        .map_or_else(Vec::new, |(_, t)| t.by_reason.keys().collect());
    for reason in reasons {
        let count = tallies[0].1.by_reason.get(reason).map_or(0, |e| e.0);
        let _ = write!(out, "| {reason} | {count} |");
        for (_, t) in &tallies {
            let _ = write!(out, " {} |", t.by_reason.get(reason).map_or(0, |e| e.1));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::labelled::{Label, Wrong};
    use crate::tracing_scorecard::cases;

    /// A made-up tracing of `letter` with `label`, as a saved file holds it.
    fn saved(letter: &str, drawn: &cases::Strokes, label: Label) -> LabelledTracing {
        let rec = cases::recording(drawn);
        let path: Vec<serde_json::Value> = rec
            .path
            .iter()
            .map(|p| match &p.kind {
                Some(k) => serde_json::json!({"x": p.x, "y": p.y, "type": k}),
                None => serde_json::json!({"x": p.x, "y": p.y}),
            })
            .collect();
        let json = serde_json::json!({
            "boundary": {"capLine": 0, "baseLine": 100},
            "path": path,
        })
        .to_string();
        LabelledTracing::new(letter, "Tracing", label, &json).unwrap_or_else(|| panic!("parses"))
    }

    #[test]
    fn with_no_tracings_it_says_so() {
        assert!(render(&[]).contains("No labelled tracings here yet."));
    }

    #[test]
    fn each_check_is_scored_against_the_labels() {
        let o = cases::strokes("o");
        let tracings = vec![
            saved("o", &o, Label::Right),
            saved("o", &cases::backwards(&o), Label::Wrong(Wrong::Direction)),
        ];
        let md = render(&tracings);
        // points passes the backwards o (a wrong pass); curves gets both.
        assert!(md.contains("| `points` | 2 | 1 | 1 | 0 | o |"), "{md}");
        assert!(
            md.contains("| `curves` on v0 (traced) | 2 | 2 | 0 | 0 |  |"),
            "{md}"
        );
        assert!(md.contains("| direction | 1 | 0 | 1 |"), "{md}");
        assert!(md.contains("| right | 1 | 1 | 1 |"), "{md}");
    }

    #[test]
    fn a_bad_line_names_its_file_and_line() {
        let dir = std::env::temp_dir().join(format!("tracings-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("a.jsonl"), "\n{\"nope\": 1}\n");
        let err = read(&dir.to_string_lossy()).err().unwrap_or_default();
        assert!(err.contains("a.jsonl line 2"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(read("/no/such/dir").map(|t| t.len()), Ok(0));
    }
}
