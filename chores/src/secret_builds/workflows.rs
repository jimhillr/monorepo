//! SEC-009: workflow steps that hold a stored secret build nothing.
//!
//! Read line by line (chores has no YAML parser): the workflow's `env:`,
//! each job's `env:` and each step under a job's `steps:`. A step holds a
//! secret when any of those mentions `secrets.` other than the job's own
//! `secrets.GITHUB_TOKEN`.

use std::path::Path;

use anyhow::{Context, Result};

use super::Finding;
use super::scan::find_build;

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

fn blank(line: &str) -> bool {
    let t = line.trim();
    t.is_empty() || t.starts_with('#')
}

/// Whether text names a stored secret.
pub fn has_secret(text: &str) -> bool {
    text.match_indices("secrets.")
        .any(|(i, _)| !text[i..].starts_with("secrets.GITHUB_TOKEN"))
}

/// The end of the block under the key `lines[start]`: deeper lines, and a
/// list at the key's own indent (`steps:` then `- name:` under it).
fn block(lines: &[&str], start: usize) -> usize {
    let base = indent(lines[start]);
    let mut end = start + 1;
    while end < lines.len()
        && (blank(lines[end])
            || indent(lines[end]) > base
            || (indent(lines[end]) == base && lines[end].trim_start().starts_with("- ")))
    {
        end += 1;
    }
    end
}

/// A step's `run:` script.
fn run_script(step: &[&str]) -> String {
    for (i, line) in step.iter().enumerate() {
        let t = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = t.strip_prefix("run:") {
            let rest = rest.trim();
            if rest.starts_with('|') || rest.starts_with('>') {
                let base = indent(line);
                return step[i + 1..]
                    .iter()
                    .take_while(|l| l.trim().is_empty() || indent(l) > base)
                    .copied()
                    .collect::<Vec<_>>()
                    .join("\n");
            }
            return rest.to_string();
        }
    }
    String::new()
}

/// A step's name: its `name:`, else its `uses:`, else its first line.
fn step_name(step: &[&str]) -> String {
    for key in ["name:", "uses:", "run:"] {
        for line in step {
            let t = line.trim_start().trim_start_matches("- ");
            if let Some(rest) = t.strip_prefix(key) {
                return rest.trim().trim_matches('"').to_string();
            }
        }
    }
    String::new()
}

/// Split a job's `steps:` block into steps.
fn steps<'a>(lines: &[&'a str]) -> Vec<Vec<&'a str>> {
    let Some(first) = lines.iter().position(|l| l.trim_start().starts_with("- ")) else {
        return Vec::new();
    };
    let item = indent(lines[first]);
    let mut out: Vec<Vec<&str>> = Vec::new();
    for line in &lines[first..] {
        if !blank(line) && indent(line) == item && line.trim_start().starts_with("- ") {
            out.push(Vec::new());
        }
        if let Some(step) = out.last_mut() {
            step.push(line);
        }
    }
    out
}

/// One job: its env holds a secret, and its steps.
fn check_job(file: &str, job: &str, lines: &[&str], outer_secret: bool) -> Vec<Finding> {
    let mut job_secret = outer_secret;
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i].trim();
        let end = block(lines, i);
        if t == "env:" {
            job_secret |= has_secret(&lines[i..end].join("\n"));
        } else if t == "steps:" {
            for step in steps(&lines[i + 1..end]) {
                found.push((
                    step_name(&step),
                    has_secret(&step.join("\n")),
                    run_script(&step),
                ));
            }
        }
        i = end;
    }
    found
        .into_iter()
        .filter(|(_, secret, _)| *secret || job_secret)
        .filter_map(|(name, _, script)| {
            Some(Finding {
                code: "SEC-009",
                file: file.to_string(),
                place: format!("{job} / {name}"),
                build: find_build(&script)?,
            })
        })
        .collect()
}

/// SEC-009 findings in one workflow's text.
pub fn check_workflow(file: &str, text: &str) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let mut top_secret = false;
    let mut findings = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let end = block(&lines, i);
        match lines[i].trim_end() {
            "env:" => top_secret |= has_secret(&lines[i..end].join("\n")),
            "jobs:" => {
                let mut j = i + 1;
                while j < end {
                    let job_end = block(&lines, j);
                    if !blank(lines[j]) {
                        let job = lines[j].trim().trim_end_matches(':');
                        findings.extend(check_job(file, job, &lines[j + 1..job_end], top_secret));
                    }
                    j = job_end;
                }
            }
            _ => {}
        }
        i = end;
    }
    findings
}

/// SEC-009 over every workflow in .github/workflows.
pub fn check_workflows(root: &Path) -> Result<Vec<Finding>> {
    let dir = root.join(".github/workflows");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("yml") || e.eq_ignore_ascii_case("yaml"))
        })
        .collect();
    names.sort();
    let mut findings = Vec::new();
    for name in names {
        let file = format!(".github/workflows/{name}");
        let text =
            std::fs::read_to_string(root.join(&file)).with_context(|| format!("reading {file}"))?;
        findings.extend(check_workflow(&file, &text));
    }
    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORKFLOW: &str = "\
name: t
on: push
jobs:
  deploy:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@x
      - name: Build
        run: mise run release
      - name: Deploy
        env:
          CLOUDFLARE_API_TOKEN: ${{ secrets.CLOUDFLARE_API_TOKEN }}
        run: |
          # cargo is not run here
          mise run deploy
      - name: Bad
        env:
          TOKEN: ${{ secrets.TOKEN }}
        run: |
          cargo run -p x
  other:
    env:
      KEY: ${{ secrets.KEY }}
    steps:
    - name: Tests
      run: cargo test
    - name: Token only
      env:
        GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
      run: cargo run -p y
";

    #[test]
    fn flags_steps_that_build_with_a_secret() {
        let found = check_workflow("w.yml", WORKFLOW);
        let places: Vec<&str> = found.iter().map(|f| f.place.as_str()).collect();
        assert_eq!(
            places,
            ["deploy / Bad", "other / Tests", "other / Token only"]
        );
    }

    #[test]
    fn the_job_token_is_not_a_stored_secret() {
        assert!(!has_secret("GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}"));
        assert!(has_secret(
            "A: ${{ secrets.GITHUB_TOKEN }}\nB: ${{ secrets.X }}"
        ));
    }
}
