//! Checks Markdown Mermaid diagrams and doc SVGs against `standards/docs/diagrams.md`:
//!
//! - `DIA-102`: only stable Mermaid diagram types (`flowchart`, `graph`,
//!   `sequenceDiagram`, `stateDiagram-v2`, `stateDiagram`, `erDiagram`,
//!   `classDiagram`, `gantt`, `gitGraph`); no `@{ shape: ... }` syntax.
//! - `DIA-103`: no `%%{init:...}%%` blocks, `themeVariables`, or `style` lines.
//! - `DIA-201`: prose caption in the paragraph immediately before a diagram.
//! - `DIA-202`: node (>15) or edge (>20) counts over limits (warning only).
//! - `DIA-205`: every Mermaid block has `accTitle:` and `accDescr:`.
//! - `DIA-301`/`DIA-302`: an `.svg` inside a `docs/` folder (other than
//!   `favicon.svg`) must either have a sibling `.mmd` or an embedded Excalidraw
//!   scene.
//!
//! Existing findings listed in `standards/diagrams-baseline.toml` are suppressed
//! so the baseline only shrinks over time (`issues/diagrams-check.md`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const STABLE_TYPES: &[&str] = &[
    "flowchart",
    "graph",
    "sequenceDiagram",
    "stateDiagram-v2",
    "stateDiagram",
    "erDiagram",
    "classDiagram",
    "gantt",
    "gitGraph",
];

const MAX_NODES_WARN: usize = 15;
const MAX_EDGES_WARN: usize = 20;

/// Severity of one diagram finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Error,
    Warning,
}

/// One diagram rule finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub rule: String,
    pub level: Level,
    pub message: String,
}

#[derive(Debug, Default, Deserialize, Serialize)]
struct Baseline {
    #[serde(default)]
    entry: Vec<BaselineEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
struct BaselineEntry {
    file: String,
    rule: String,
}

/// Output of `chores diagrams`.
#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub errors: Vec<Finding>,
    pub warnings: Vec<Finding>,
    pub baselined: usize,
}

/// Checks all tracked Markdown and doc SVG files under `root`.
pub fn check(root: &Path) -> Result<Report> {
    let files = tracked_files(root)?;
    let baseline = load_baseline(root)?;
    let mut raw_errors = Vec::new();
    let mut warnings = Vec::new();

    for rel in &files {
        if rel.ends_with(".md") {
            let path = root.join(rel);
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let (errs, warns) = check_markdown(rel, &text);
            raw_errors.extend(errs);
            warnings.extend(warns);
        } else if rel.ends_with(".svg") && is_doc_svg(rel) {
            let path = root.join(rel);
            if let Some(f) = check_doc_svg(root, rel, &path) {
                raw_errors.push(f);
            }
        }
    }

    let mut errors = Vec::new();
    let mut baselined = 0usize;
    for f in raw_errors {
        let key = BaselineEntry {
            file: f.file.clone(),
            rule: f.rule.clone(),
        };
        if baseline.contains(&key) {
            baselined += 1;
        } else {
            errors.push(f);
        }
    }

    Ok(Report {
        errors,
        warnings,
        baselined,
    })
}

/// Generates a TOML baseline covering every current error finding.
pub fn generate_baseline_toml(root: &Path) -> Result<String> {
    let files = tracked_files(root)?;
    let mut entries = BTreeSet::new();
    for rel in &files {
        if rel.ends_with(".md") {
            if let Ok(text) = fs::read_to_string(root.join(rel)) {
                let (errs, _) = check_markdown(rel, &text);
                for f in errs {
                    entries.insert(BaselineEntry {
                        file: f.file,
                        rule: f.rule,
                    });
                }
            }
        } else if rel.ends_with(".svg")
            && is_doc_svg(rel)
            && let Some(f) = check_doc_svg(root, rel, &root.join(rel))
        {
            entries.insert(BaselineEntry {
                file: f.file,
                rule: f.rule,
            });
        }
    }

    let mut out = String::from(
        "# Existing diagram findings predating `chores diagrams` (issues/diagrams-check.md).\n\
         # This baseline only shrinks: fix findings when touching a file and remove its entry.\n\n",
    );
    for e in entries {
        out.push_str(&format!(
            "[[entry]]\nfile = \"{}\"\nrule = \"{}\"\n\n",
            e.file, e.rule
        ));
    }
    Ok(out)
}

/// Formats a human-readable summary of `report`.
#[must_use]
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    for w in &report.warnings {
        out.push_str(&format!(
            "warning[{}] {}:{}: {}\n",
            w.rule, w.file, w.line, w.message
        ));
    }
    for e in &report.errors {
        out.push_str(&format!(
            "error[{}] {}:{}: {}\n",
            e.rule, e.file, e.line, e.message
        ));
    }
    if report.errors.is_empty() {
        out.push_str(&format!(
            "diagrams: ok ({} baselined, {} warning(s))\n",
            report.baselined,
            report.warnings.len()
        ));
    } else {
        out.push_str(&format!(
            "diagrams: {} error(s), {} baselined, {} warning(s)\n",
            report.errors.len(),
            report.baselined,
            report.warnings.len()
        ));
    }
    out
}

fn load_baseline(root: &Path) -> Result<BTreeSet<BaselineEntry>> {
    let path = root.join("standards/diagrams-baseline.toml");
    if !path.exists() {
        return Ok(BTreeSet::new());
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let parsed: Baseline =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    Ok(parsed.entry.into_iter().collect())
}

fn tracked_files(root: &Path) -> Result<Vec<String>> {
    let output = Command::new("git")
        .args(["ls-files", "--", "*.md", "*.svg"])
        .current_dir(root)
        .output()
        .context("running git ls-files for diagrams check")?;
    if !output.status.success() {
        anyhow::bail!("git ls-files failed");
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Ok(stdout
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
        .collect())
}

fn is_doc_svg(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    if !parts.contains(&"docs") {
        return false;
    }
    let filename = parts.last().copied().unwrap_or("");
    filename != "favicon.svg" && !parts.contains(&"favicons")
}

fn check_doc_svg(root: &Path, rel: &str, path: &Path) -> Option<Finding> {
    let mmd = path.with_extension("mmd");
    if mmd.exists() {
        return None;
    }
    if rel.ends_with(".excalidraw.svg") {
        if let Ok(content) = fs::read_to_string(path)
            && content.contains("excalidraw")
        {
            return None;
        }
        return Some(Finding {
            file: rel.to_string(),
            line: 1,
            rule: "DIA-301".to_string(),
            level: Level::Error,
            message: "Excalidraw SVG is missing an embedded scene".to_string(),
        });
    }
    // Check if it's an SVG with embedded Excalidraw scene anyway.
    if let Ok(content) = fs::read_to_string(path)
        && content.contains("excalidraw")
    {
        return None;
    }
    let _ = root;
    Some(Finding {
        file: rel.to_string(),
        line: 1,
        rule: "DIA-302".to_string(),
        level: Level::Error,
        message: "SVG in docs/ has neither a sibling .mmd source nor an embedded Excalidraw scene"
            .to_string(),
    })
}

/// Checks all fenced Mermaid blocks in a single Markdown document.
#[must_use]
pub fn check_markdown(file: &str, text: &str) -> (Vec<Finding>, Vec<Finding>) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let lines: Vec<&str> = text.lines().collect();

    let mut i = 0usize;
    let mut outer_fence_ticks: Option<usize> = None;

    while i < lines.len() {
        let trimmed = lines[i].trim_start();
        let ticks = leading_backticks(trimmed);

        if let Some(outer) = outer_fence_ticks {
            if ticks >= outer && trimmed[ticks..].trim().is_empty() {
                outer_fence_ticks = None;
            }
            i += 1;
            continue;
        }

        if ticks >= 3 {
            let info = trimmed[ticks..].trim();
            if ticks >= 4 {
                // Outer example fence (e.g. ````markdown) — skip inner example blocks.
                outer_fence_ticks = Some(ticks);
                i += 1;
                continue;
            }
            if info == "mermaid" || info.starts_with("mermaid ") {
                let start_line = i + 1; // 1-indexed
                let caption_ok = has_prose_caption(&lines, i);
                let mut body = Vec::new();
                i += 1;
                while i < lines.len() {
                    let t = lines[i].trim_start();
                    if leading_backticks(t) >= ticks && t[leading_backticks(t)..].trim().is_empty()
                    {
                        break;
                    }
                    body.push((i + 1, lines[i]));
                    i += 1;
                }
                check_mermaid_block(
                    file,
                    start_line,
                    caption_ok,
                    &body,
                    &mut errors,
                    &mut warnings,
                );
            } else {
                // Skip non-mermaid code block.
                i += 1;
                while i < lines.len() {
                    let t = lines[i].trim_start();
                    if leading_backticks(t) >= ticks && t[leading_backticks(t)..].trim().is_empty()
                    {
                        break;
                    }
                    i += 1;
                }
            }
        }
        i += 1;
    }

    (errors, warnings)
}

fn leading_backticks(s: &str) -> usize {
    s.bytes().take_while(|&b| b == b'`').count()
}

fn has_prose_caption(lines: &[&str], fence_idx: usize) -> bool {
    let mut j = fence_idx;
    while j > 0 {
        j -= 1;
        let t = lines[j].trim();
        if t.is_empty() {
            continue;
        }
        // Reject headings, code fences, horizontal rules, HTML comments.
        if t.starts_with('#')
            || t.starts_with("```")
            || t.starts_with("---")
            || t.starts_with("<!--")
        {
            return false;
        }
        return true;
    }
    false
}

fn check_mermaid_block(
    file: &str,
    start_line: usize,
    caption_ok: bool,
    body: &[(usize, &str)],
    errors: &mut Vec<Finding>,
    warnings: &mut Vec<Finding>,
) {
    if !caption_ok {
        errors.push(Finding {
            file: file.to_string(),
            line: start_line,
            rule: "DIA-201".to_string(),
            level: Level::Error,
            message: "Mermaid diagram has no prose caption sentence before it".to_string(),
        });
    }

    let mut diagram_type_checked = false;
    let mut has_init_or_style = false;
    let mut has_acc_title = false;
    let mut has_acc_descr = false;
    let mut nodes: BTreeMap<String, ()> = BTreeMap::new();
    let mut edges = 0usize;

    for &(line_no, raw) in body {
        let t = raw.trim();
        if t.is_empty() {
            continue;
        }
        if t.contains("%%{init") || t.contains("themeVariables") || t.starts_with("style ") {
            if !has_init_or_style {
                has_init_or_style = true;
                errors.push(Finding {
                    file: file.to_string(),
                    line: line_no,
                    rule: "DIA-103".to_string(),
                    level: Level::Error,
                    message: "Mermaid diagram contains forbidden theme/init/style override"
                        .to_string(),
                });
            }
            continue;
        }
        if t.starts_with("%%") {
            continue;
        }
        if !diagram_type_checked {
            diagram_type_checked = true;
            let first_word = t.split_whitespace().next().unwrap_or("");
            if !STABLE_TYPES.contains(&first_word) {
                errors.push(Finding {
                    file: file.to_string(),
                    line: line_no,
                    rule: "DIA-102".to_string(),
                    level: Level::Error,
                    message: format!("unsupported Mermaid diagram type `{first_word}`"),
                });
            }
            continue;
        }
        if t.contains("@{") && t.contains("shape:") {
            errors.push(Finding {
                file: file.to_string(),
                line: line_no,
                rule: "DIA-102".to_string(),
                level: Level::Error,
                message: "Mermaid `@{ shape: ... }` syntax is not allowed (DIA-102)".to_string(),
            });
        }
        if t.starts_with("accTitle:") {
            has_acc_title = true;
            continue;
        }
        if t.starts_with("accDescr:") || t.starts_with("accDescr ") || t == "accDescr{" {
            has_acc_descr = true;
            continue;
        }

        // Count rough edges and nodes for DIA-202 advisory warning.
        if t.contains("-->")
            || t.contains("-.->")
            || t.contains("==>")
            || t.contains("->>")
            || t.contains("-->>")
        {
            edges += 1;
        } else if !t.starts_with("subgraph ")
            && t != "end"
            && !t.starts_with("direction ")
            && !t.starts_with("classDef ")
            && !t.starts_with("class ")
            && let Some(id) = t.split(['[', '(', '{', ' ']).next()
            && !id.is_empty()
            && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            nodes.insert(id.to_string(), ());
        }
    }

    if !has_acc_title || !has_acc_descr {
        errors.push(Finding {
            file: file.to_string(),
            line: start_line,
            rule: "DIA-205".to_string(),
            level: Level::Error,
            message: "Mermaid diagram is missing `accTitle:` and/or `accDescr:`".to_string(),
        });
    }

    if nodes.len() > MAX_NODES_WARN || edges > MAX_EDGES_WARN {
        warnings.push(Finding {
            file: file.to_string(),
            line: start_line,
            rule: "DIA-202".to_string(),
            level: Level::Warning,
            message: format!(
                "diagram has {} nodes and {} edges (recommended <= {MAX_NODES_WARN} nodes, <= {MAX_EDGES_WARN} edges)",
                nodes.len(),
                edges
            ),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_clean_mermaid_block_with_caption_and_accessibility() {
        let md = "# Title\n\nA change passes CI before the gate lands it.\n\n```mermaid\nflowchart LR\n  accTitle: Merge flow\n  accDescr: PR goes through CI to the gate.\n  pr[\"PR\"] --> ci[\"CI\"]\n  ci --> gate[\"Gate\"]\n```\n";
        let (errs, warns) = check_markdown("docs/a.md", md);
        assert!(errs.is_empty(), "unexpected errors: {errs:?}");
        assert!(warns.is_empty(), "unexpected warnings: {warns:?}");
    }

    #[test]
    fn flags_missing_caption_bad_type_style_and_missing_acc() {
        let md = "# Heading\n\n```mermaid\n%%{init: {'theme': 'dark'}}%%\narchitecture-beta\n  style a fill:#f00\n  a --> b\n```\n";
        let (errs, _) = check_markdown("docs/b.md", md);
        let rules: BTreeSet<&str> = errs.iter().map(|f| f.rule.as_str()).collect();
        assert!(rules.contains("DIA-102"), "{rules:?}");
        assert!(rules.contains("DIA-103"), "{rules:?}");
        assert!(rules.contains("DIA-201"), "{rules:?}");
        assert!(rules.contains("DIA-205"), "{rules:?}");
    }

    #[test]
    fn skips_nested_four_backtick_example_blocks() {
        let md = "Example:\n\n````markdown\n```mermaid\nflowchart LR\n  a --> b\n```\n````\n";
        let (errs, _) = check_markdown("docs/ex.md", md);
        assert!(errs.is_empty(), "example block should be skipped: {errs:?}");
    }
}
