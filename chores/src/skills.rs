//! `chores skills`: validates `.agents/skills/*/SKILL.md` against the Agent
//! Skills specification (<https://agentskills.io/specification>) and checks
//! that `.claude/skills` is a symlink to `../.agents/skills`.
//!
//! Replaces the Python + `pip install skills-ref` step in
//! `.github/workflows/pull-request-agent-skills.yml` with a compiled Rust check
//! that runs in milliseconds both locally (`chores hooks`) and in CI.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

const ALLOWED_KEYS: &[&str] = &[
    "name",
    "description",
    "license",
    "compatibility",
    "metadata",
    "allowed-tools",
];

/// Validates all skills under `<root>/.agents/skills` and the `.claude/skills`
/// symlink. Returns a list of human-readable problems (empty means valid).
pub fn check(root: &Path) -> Result<Vec<String>> {
    let mut errors = Vec::new();

    // 1. Check .claude/skills symlink.
    let claude_link = root.join(".claude/skills");
    match fs::read_link(&claude_link) {
        Ok(target) => {
            let s = target.to_string_lossy();
            if s != "../.agents/skills" {
                errors.push(format!(
                    ".claude/skills must be a symlink to ../.agents/skills (found: '{s}')"
                ));
            }
        }
        Err(e) => {
            errors.push(format!(
                ".claude/skills must be a symlink to ../.agents/skills ({e})"
            ));
        }
    }

    // 2. Check every subdirectory in .agents/skills/.
    let skills_dir = root.join(".agents/skills");
    let entries =
        fs::read_dir(&skills_dir).with_context(|| format!("reading {}", skills_dir.display()))?;
    let mut dirs = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            dirs.push(entry.path());
        }
    }
    dirs.sort();

    for dir in dirs {
        let Some(dir_name) = dir.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let skill_md = dir.join("SKILL.md");
        if !skill_md.is_file() {
            errors.push(format!(
                ".agents/skills/{dir_name}: missing required SKILL.md"
            ));
            continue;
        }
        let text = fs::read_to_string(&skill_md)
            .with_context(|| format!("reading {}", skill_md.display()))?;
        for problem in validate_skill_md(dir_name, &text) {
            errors.push(format!(".agents/skills/{dir_name}/SKILL.md: {problem}"));
        }
    }
    Ok(errors)
}

/// Validates a single `SKILL.md`'s YAML frontmatter against the Agent Skills
/// specification.
#[must_use]
pub fn validate_skill_md(dir_name: &str, text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(fm) = extract_frontmatter(text) else {
        errors.push("missing YAML frontmatter delimited by ---".to_string());
        return errors;
    };

    let mut name: Option<String> = None;
    let mut description: Option<String> = None;
    let mut current_key: Option<String> = None;

    for raw in fm.lines() {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        // Indented continuation line (nested map like `metadata:` or folded text).
        if raw.starts_with(' ') || raw.starts_with('\t') {
            if current_key.as_deref() == Some("description")
                && let Some(d) = description.as_mut()
            {
                if !d.is_empty() {
                    d.push(' ');
                }
                d.push_str(trimmed);
            }
            continue;
        }
        let Some((key, val)) = raw.split_once(':') else {
            errors.push(format!("invalid frontmatter line: {raw}"));
            continue;
        };
        let key = key.trim();
        let val = val.trim().trim_matches('"').trim_matches('\'');
        if !ALLOWED_KEYS.contains(&key) {
            errors.push(format!("unknown frontmatter key `{key}`"));
        }
        current_key = Some(key.to_string());
        match key {
            "name" => name = Some(val.to_string()),
            "description" => {
                // Handle YAML block scalar markers (`>`, `|`, `>-`, `|-`).
                let initial = if matches!(val, ">" | "|" | ">-" | "|-") {
                    String::new()
                } else {
                    val.to_string()
                };
                description = Some(initial);
            }
            _ => {}
        }
    }

    match name {
        None => errors.push("missing required `name` field".to_string()),
        Some(n) => {
            if !is_valid_skill_name(&n) {
                errors.push(format!(
                    "invalid `name` `{n}`: must be 1..=64 lowercase alphanumeric chars or single hyphens"
                ));
            }
            if n != dir_name {
                errors.push(format!(
                    "`name` `{n}` does not match directory name `{dir_name}`"
                ));
            }
        }
    }

    match description {
        None => errors.push("missing required `description` field".to_string()),
        Some(d) => {
            let d = d.trim();
            if d.is_empty() {
                errors.push("`description` must not be empty".to_string());
            } else if d.chars().count() > 1024 {
                errors.push(format!(
                    "`description` is {} chars (max 1024)",
                    d.chars().count()
                ));
            }
        }
    }

    errors
}

fn extract_frontmatter(text: &str) -> Option<&str> {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))?;
    let end = rest.find("\n---").or_else(|| rest.find("\r\n---"))?;
    Some(&rest[..end])
}

fn is_valid_skill_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Runs `chores skills`, printing findings and returning `true` if all pass.
pub fn run(root: &Path) -> Result<bool> {
    let errors = check(root)?;
    if errors.is_empty() {
        println!("skills: ok");
        return Ok(true);
    }
    for e in &errors {
        eprintln!("skills: {e}");
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_skill_passes() {
        let md = "---\nname: my-skill\ndescription: Does a useful thing.\nmetadata:\n  replaces: old.md\n---\n\n# Body\n";
        assert!(validate_skill_md("my-skill", md).is_empty());
    }

    #[test]
    fn catches_mismatched_name_unknown_key_and_missing_description() {
        let md = "---\nname: other-name\nextra: nope\n---\n";
        let errs = validate_skill_md("my-skill", md);
        assert!(errs.iter().any(|e| e.contains("does not match directory")));
        assert!(errs.iter().any(|e| e.contains("unknown frontmatter key")));
        assert!(
            errs.iter()
                .any(|e| e.contains("missing required `description`"))
        );
    }

    #[test]
    fn rejects_invalid_skill_names() {
        assert!(is_valid_skill_name("start-a-new-task"));
        assert!(!is_valid_skill_name("Start-Upper"));
        assert!(!is_valid_skill_name("-leading"));
        assert!(!is_valid_skill_name("double--hyphen"));
        assert!(!is_valid_skill_name(""));
    }
}
