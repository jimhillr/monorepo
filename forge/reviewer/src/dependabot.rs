//! Dependabot version-bump parsing, semver safety checks, and pinned-dependency
//! guards (`AGENTS.md` + forge decision 0008).

use std::collections::BTreeSet;

/// One parsed dependency version bump from a Dependabot PR title or body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionBump {
    pub package: String,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Semver {
    major: u64,
    minor: u64,
    patch: u64,
}

fn parse_semver(raw: &str) -> Option<Semver> {
    let stripped = raw
        .trim()
        .trim_matches(|c| matches!(c, '`' | '\'' | '"' | ',' | '.' | ')' | '('));
    let cleaned = stripped.strip_prefix('v').unwrap_or(stripped);
    let mut parts = cleaned.split('.');
    let major = parse_strict_u64(parts.next()?)?;
    let minor = parse_strict_u64(parts.next()?)?;
    let patch = parse_strict_u64(parts.next()?)?;
    if parts.next().is_some() {
        return None;
    }
    Some(Semver {
        major,
        minor,
        patch,
    })
}

fn parse_strict_u64(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// Validates that a version bump is strictly ascending and only a patch or
/// minor bump (rejects major bumps `A != X` and `0.x` minor bumps `X == 0 && B != Y`).
///
/// # Errors
///
/// Returns a skip reason if either version cannot be parsed as `X.Y.Z`, if the
/// bump is not ascending, or if it is a major or `0.x` minor bump.
pub fn validate_safe_semver_bump(bump: &VersionBump) -> Result<(), String> {
    let from = parse_semver(&bump.from).ok_or_else(|| {
        format!(
            "unparseable 'from' version '{}' for '{}'",
            bump.from, bump.package
        )
    })?;
    let to = parse_semver(&bump.to).ok_or_else(|| {
        format!(
            "unparseable 'to' version '{}' for '{}'",
            bump.to, bump.package
        )
    })?;
    if to <= from {
        return Err(format!(
            "non-ascending version change for '{}' ({} -> {})",
            bump.package, bump.from, bump.to
        ));
    }
    if to.major != from.major {
        return Err(format!(
            "major version bump for '{}' ({} -> {}) requires human review",
            bump.package, bump.from, bump.to
        ));
    }
    if from.major == 0 && to.minor != from.minor {
        return Err(format!(
            "0.x minor bump for '{}' ({} -> {}) counts as major and requires human review",
            bump.package, bump.from, bump.to
        ));
    }
    Ok(())
}

/// Checks `AGENTS.md` pinned dependencies (`dioxus` in `cahokia`, `sycamore` in
/// `sparkhill/website` and `profiles/jimhillr`, `terrars` in `infra`).
pub fn matches_pinned_dependency(package: &str, files: &[String]) -> Option<String> {
    let pkg = package.to_ascii_lowercase();
    let is_pkg = |base: &str| {
        pkg == base || pkg.starts_with(&format!("{base}-")) || pkg.starts_with(&format!("{base}_"))
    };

    if files.iter().any(|f| f.starts_with("cahokia/")) && is_pkg("dioxus") {
        return Some(format!("{package} in cahokia"));
    }
    if files
        .iter()
        .any(|f| f.starts_with("sparkhill/website/") || f.starts_with("profiles/jimhillr/"))
        && is_pkg("sycamore")
    {
        return Some(format!("{package} in perseus site"));
    }
    if files.iter().any(|f| f.starts_with("infra/")) && is_pkg("terrars") {
        return Some(format!("{package} in infra"));
    }
    None
}

/// Extracts `N` from Dependabot group titles such as
/// `"Bump the rust-dependencies group in /cookbook with 3 updates"`.
pub fn expected_group_update_count(title: &str) -> Option<usize> {
    let lower = title.to_ascii_lowercase();
    let idx = lower.find(" with ")?;
    let after = &lower[idx + 6..];
    let mut tokens = after.split_whitespace();
    let count: usize = tokens.next()?.parse().ok()?;
    let unit = tokens.next()?;
    unit.starts_with("update").then_some(count)
}

/// Parses version bumps from a Dependabot PR title and body (supports both
/// single-package titles and grouped PR Markdown tables / bullet lines).
pub fn parse_bumps(title: &str, body: &str) -> Vec<VersionBump> {
    let mut bumps = Vec::new();
    let mut seen = BTreeSet::new();

    if let Some(bump) = parse_from_to_sentence(title) {
        push_unique(&mut bumps, &mut seen, bump);
    }

    let mut in_table = false;
    for raw_line in body.lines() {
        let line = raw_line.trim();
        if let Some(table_event) = parse_table_line(line, in_table) {
            match table_event {
                TableLine::Header => in_table = true,
                TableLine::Separator => {}
                TableLine::Row(bump) => push_unique(&mut bumps, &mut seen, bump),
            }
            continue;
        }
        in_table = false;

        if let Some(bump) = parse_from_to_sentence(line).or_else(|| parse_arrow_bump(line)) {
            push_unique(&mut bumps, &mut seen, bump);
        }
    }

    bumps
}

enum TableLine {
    Header,
    Separator,
    Row(VersionBump),
}

fn parse_table_line(line: &str, in_table: bool) -> Option<TableLine> {
    if !(line.starts_with('|') && line.ends_with('|')) {
        return None;
    }
    let cols: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
    if cols.len() < 3 {
        return None;
    }
    if cols[0].eq_ignore_ascii_case("package")
        && cols[1].eq_ignore_ascii_case("from")
        && cols[2].eq_ignore_ascii_case("to")
    {
        return Some(TableLine::Header);
    }
    if cols[0].chars().all(|c| matches!(c, '-' | ':' | ' ')) {
        return Some(TableLine::Separator);
    }
    if !in_table {
        return None;
    }
    let package = clean_markdown_name(cols[0]);
    let from = clean_version_token(cols[1]);
    let to = clean_version_token(cols[2]);
    if package.is_empty() || from.is_empty() || to.is_empty() {
        return None;
    }
    Some(TableLine::Row(VersionBump { package, from, to }))
}

fn push_unique(
    bumps: &mut Vec<VersionBump>,
    seen: &mut BTreeSet<(String, String, String)>,
    bump: VersionBump,
) {
    let key = (
        bump.package.to_ascii_lowercase(),
        bump.from.clone(),
        bump.to.clone(),
    );
    if !bump.package.is_empty() && seen.insert(key) {
        bumps.push(bump);
    }
}

fn parse_from_to_sentence(line: &str) -> Option<VersionBump> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let from_pos = tokens.iter().position(|t| t.eq_ignore_ascii_case("from"))?;
    let to_pos = tokens
        .iter()
        .skip(from_pos + 1)
        .position(|t| t.eq_ignore_ascii_case("to"))
        .map(|i| i + from_pos + 1)?;
    if from_pos == 0 || from_pos + 1 >= to_pos || to_pos + 1 >= tokens.len() {
        return None;
    }
    let from = clean_version_token(tokens[from_pos + 1]);
    let to = clean_version_token(tokens[to_pos + 1]);
    if parse_semver(&from).is_none() && parse_semver(&to).is_none() {
        return None;
    }
    let package = clean_markdown_name(tokens[from_pos - 1]);
    (!package.is_empty()).then_some(VersionBump { package, from, to })
}

fn parse_arrow_bump(line: &str) -> Option<VersionBump> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let arrow = tokens.iter().position(|t| *t == "->" || *t == "→")?;
    if arrow < 2 || arrow + 1 >= tokens.len() {
        return None;
    }
    let from = clean_version_token(tokens[arrow - 1]);
    let to = clean_version_token(tokens[arrow + 1]);
    if parse_semver(&from).is_none() && parse_semver(&to).is_none() {
        return None;
    }
    let package = clean_markdown_name(tokens[arrow - 2]);
    (!package.is_empty()).then_some(VersionBump { package, from, to })
}

fn clean_markdown_name(raw: &str) -> String {
    let trimmed = raw
        .trim()
        .trim_start_matches('-')
        .trim()
        .trim_matches('`')
        .trim_end_matches(':');
    if let Some(rest) = trimmed.strip_prefix('[')
        && let Some((name, _)) = rest.split_once("](")
    {
        return name.trim_matches('`').to_string();
    }
    trimmed
        .trim_matches(|c| matches!(c, '[' | ']' | '`' | ','))
        .to_string()
}

fn clean_version_token(raw: &str) -> String {
    raw.trim()
        .trim_matches(|c| matches!(c, '`' | '\'' | '"' | ',' | '.' | ')' | '('))
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_and_grouped_dependabot_bumps() {
        let single = parse_bumps("Bump serde from 1.0.228 to 1.0.229 in /cookbook", "");
        assert_eq!(
            single,
            vec![VersionBump {
                package: "serde".into(),
                from: "1.0.228".into(),
                to: "1.0.229".into(),
            }]
        );

        let body = "\
| Package | From | To |
| --- | --- | --- |
| [serde](https://github.com/serde-rs/serde) | `1.0.228` | `1.0.229` |
| [toml](https://github.com/toml-rs/toml) | `0.8.22` | `0.8.23` |
";
        let grouped = parse_bumps(
            "Bump the rust-dependencies group in /cookbook with 2 updates",
            body,
        );
        assert_eq!(grouped.len(), 2);
        assert_eq!(
            expected_group_update_count(
                "Bump the rust-dependencies group in /cookbook with 2 updates"
            ),
            Some(2)
        );
    }

    #[test]
    fn validates_patch_minor_and_rejects_major_and_zero_x_minor() {
        let ok_patch = VersionBump {
            package: "serde".into(),
            from: "1.0.228".into(),
            to: "1.0.229".into(),
        };
        let ok_minor = VersionBump {
            package: "serde".into(),
            from: "1.0.228".into(),
            to: "1.1.0".into(),
        };
        let ok_zero_patch = VersionBump {
            package: "toml".into(),
            from: "0.8.22".into(),
            to: "0.8.23".into(),
        };
        assert!(validate_safe_semver_bump(&ok_patch).is_ok());
        assert!(validate_safe_semver_bump(&ok_minor).is_ok());
        assert!(validate_safe_semver_bump(&ok_zero_patch).is_ok());

        let bad_major = VersionBump {
            package: "serde".into(),
            from: "1.0.229".into(),
            to: "2.0.0".into(),
        };
        let bad_zero_minor = VersionBump {
            package: "toml".into(),
            from: "0.8.23".into(),
            to: "0.9.0".into(),
        };
        let bad_prerelease = VersionBump {
            package: "foo".into(),
            from: "1.0.0".into(),
            to: "1.0.1-alpha.1".into(),
        };
        assert!(validate_safe_semver_bump(&bad_major).is_err());
        assert!(validate_safe_semver_bump(&bad_zero_minor).is_err());
        assert!(validate_safe_semver_bump(&bad_prerelease).is_err());
    }

    #[test]
    fn detects_agents_md_pinned_dependencies() {
        assert!(matches_pinned_dependency("dioxus-web", &["cahokia/Cargo.lock".into()]).is_some());
        assert!(matches_pinned_dependency("dioxus", &["cookbook/Cargo.lock".into()]).is_none());
        assert!(
            matches_pinned_dependency("sycamore", &["sparkhill/website/Cargo.lock".into()])
                .is_some()
        );
        assert!(
            matches_pinned_dependency("sycamore", &["profiles/jimhillr/Cargo.lock".into()])
                .is_some()
        );
        assert!(matches_pinned_dependency("terrars", &["infra/Cargo.lock".into()]).is_some());
    }
}
