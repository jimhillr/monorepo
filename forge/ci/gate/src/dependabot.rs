//! Dependabot bumps: which version changes a Dependabot pull request makes,
//! and whether every one is a safe patch or minor bump of a dependency that
//! isn't pinned (`AGENTS.md`, forge decision 0008).
//!
//! The gate (`github::auto_review_eligible`) and the reviewer Worker
//! (`forge/reviewer`) both call [`check_bumps`], so a Dependabot PR the
//! reviewer approves is one the gate counts, grouped PRs included.

use std::collections::BTreeSet;

/// Pinned dependencies (`AGENTS.md`): `(dependency, path prefix)`. A bump of
/// the dependency (exact, `<dep>-*` or `<dep>_*`) in a change touching any
/// file under the prefix is never auto-reviewed.
pub const PINNED_DEPS: [(&str, &str); 4] = [
    ("dioxus", "cahokia/"),
    ("sycamore", "sparkhill/website/"),
    ("sycamore", "profiles/jimhillr/"),
    ("terrars", "infra/"),
];

/// One dependency version change from a Dependabot PR title or body.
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

/// Parses `v?MAJOR(.MINOR(.PATCH)?)?(+build)?`. Build metadata doesn't change
/// precedence, so `1.2.3+spec-1.1.0` is `1.2.3`. Pre-releases (`-`) and
/// anything non-numeric fail closed.
fn parse_semver(raw: &str) -> Option<Semver> {
    let trimmed = clean_version_token(raw);
    let no_v = trimmed.strip_prefix('v').unwrap_or(&trimmed);
    let core = no_v.split('+').next()?;
    if core.is_empty() || core.contains('-') {
        return None;
    }
    let mut parts = core.split('.');
    let major = parse_strict_u64(parts.next()?)?;
    let minor = parts.next().map_or(Some(0), parse_strict_u64)?;
    let patch = parts.next().map_or(Some(0), parse_strict_u64)?;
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

/// Whether a bump is a strictly forward patch or minor bump. A major bump,
/// a `0.x` minor bump and a `0.0.x` patch bump all count as breaking.
///
/// # Errors
///
/// A reason to skip when a version can't be parsed, the change isn't
/// forward, or it is breaking.
pub fn validate_safe_semver_bump(bump: &VersionBump) -> Result<(), String> {
    let unparseable = |which: &str, v: &str| {
        format!("unparseable '{which}' version '{v}' for '{}'", bump.package)
    };
    let from = parse_semver(&bump.from).ok_or_else(|| unparseable("from", &bump.from))?;
    let to = parse_semver(&bump.to).ok_or_else(|| unparseable("to", &bump.to))?;
    let what = format!("'{}' ({} -> {})", bump.package, bump.from, bump.to);
    if to <= from {
        return Err(format!("non-ascending version change for {what}"));
    }
    if to.major != from.major {
        return Err(format!(
            "major version bump for {what} requires human review"
        ));
    }
    if from.major == 0 && (from.minor == 0 || to.minor != from.minor) {
        return Err(format!(
            "0.x minor or 0.0.x bump for {what} counts as major and requires human review"
        ));
    }
    Ok(())
}

/// The pinned dependency a bump of `package` would change, if any.
#[must_use]
pub fn matches_pinned_dependency(package: &str, files: &[String]) -> Option<String> {
    let pkg = package.to_ascii_lowercase();
    PINNED_DEPS.iter().find_map(|(pin, prefix)| {
        let is_pin = pkg == *pin
            || pkg.starts_with(&format!("{pin}-"))
            || pkg.starts_with(&format!("{pin}_"));
        (is_pin && files.iter().any(|f| f.starts_with(prefix)))
            .then(|| format!("{package} in {}", prefix.trim_end_matches('/')))
    })
}

/// `N` from Dependabot group titles such as `"Bump the rust-dependencies
/// group in /cookbook with 3 updates"`.
#[must_use]
pub fn expected_group_update_count(title: &str) -> Option<usize> {
    let lower = title.to_ascii_lowercase();
    let idx = lower.find(" with ")?;
    let mut tokens = lower[idx + 6..].split_whitespace();
    let count: usize = tokens.next()?.parse().ok()?;
    tokens.next()?.starts_with("update").then_some(count)
}

/// The version bumps a Dependabot PR makes: the title (single-package PRs),
/// the `| Package | From | To |` table of grouped PRs, and Dependabot's own
/// `Bumps ...` and ``Updates `pkg` from A to B`` lines. Release notes and
/// commit lists quoted further down are ignored.
#[must_use]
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
        if (line.starts_with("Bumps ") || line.starts_with("Updates "))
            && let Some(bump) = parse_from_to_sentence(line)
        {
            push_unique(&mut bumps, &mut seen, bump);
        }
    }
    bumps
}

/// Every check a Dependabot PR's bumps must pass: at least one bump, as many
/// as a group title promises, each a safe patch or minor bump, none of a
/// pinned dependency. Returns how many bumps were checked.
///
/// # Errors
///
/// The first reason the PR isn't safe to auto-review.
pub fn check_bumps(title: &str, body: &str, files: &[String]) -> Result<usize, String> {
    let bumps = parse_bumps(title, body);
    if bumps.is_empty() {
        return Err("could not parse version bump(s) from Dependabot PR".into());
    }
    if let Some(expected) = expected_group_update_count(title)
        && bumps.len() < expected
    {
        return Err(format!(
            "Dependabot group PR lists {expected} updates but only {} version bumps were parsed",
            bumps.len()
        ));
    }
    for bump in &bumps {
        if let Some(pin) = matches_pinned_dependency(&bump.package, files) {
            return Err(format!("bumps pinned dependency '{pin}' (AGENTS.md)"));
        }
        validate_safe_semver_bump(bump)?;
    }
    Ok(bumps.len())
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

/// `<package> from <A> to <B>` anywhere in a line, with an optional
/// conventional-commit prefix and Markdown link around the package.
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
    let package = clean_markdown_name(tokens[from_pos - 1]);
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

    fn bump(package: &str, from: &str, to: &str) -> VersionBump {
        VersionBump {
            package: package.into(),
            from: from.into(),
            to: to.into(),
        }
    }

    fn files(paths: &[&str]) -> Vec<String> {
        paths.iter().map(|p| (*p).to_string()).collect()
    }

    #[test]
    fn parses_single_and_grouped_bumps() {
        let single = parse_bumps("Bump serde from 1.0.228 to 1.0.229 in /cookbook", "");
        assert_eq!(single, vec![bump("serde", "1.0.228", "1.0.229")]);

        let body = "\
| Package | From | To |
| --- | --- | --- |
| [serde](https://github.com/serde-rs/serde) | `1.0.228` | `1.0.229` |
| [toml](https://github.com/toml-rs/toml) | `0.8.22` | `0.8.23` |
";
        let title = "Bump the rust-dependencies group in /cookbook with 2 updates";
        assert_eq!(parse_bumps(title, body).len(), 2);
        assert_eq!(expected_group_update_count(title), Some(2));
    }

    #[test]
    fn reads_dependabot_lines_but_not_quoted_release_notes() {
        let body = "\
Bumps the rust-dependencies group with 1 update in the /infra directory: [toml](https://x).

Updates `toml` from 1.2.2+spec-1.1.0 to 1.2.3+spec-1.1.0
<details>
<li><a href=\"https://x\"><code>abc</code></a> Bump syn from 2.0.1 to 3.0.0</li>
- Bump syn from 2.0.1 to 3.0.0
</details>
";
        let title = "build(deps): bump toml from 1.2.2+spec-1.1.0 to 1.2.3+spec-1.1.0 in /infra \
                     in the rust-dependencies group across 1 directory";
        assert_eq!(
            parse_bumps(title, body),
            vec![bump("toml", "1.2.2+spec-1.1.0", "1.2.3+spec-1.1.0")]
        );
        assert_eq!(
            check_bumps(title, body, &files(&["infra/Cargo.lock"])),
            Ok(1)
        );
    }

    #[test]
    fn single_bump_body_with_markdown_link() {
        let body = "Bumps [cookie](https://github.com/rwf2/cookie-rs) from 0.18.1 to 0.18.3.";
        let title = "build(deps): bump cookie from 0.18.1 to 0.18.3 in /pane";
        assert_eq!(
            parse_bumps(title, body),
            vec![bump("cookie", "0.18.1", "0.18.3")]
        );
        assert_eq!(
            check_bumps(title, body, &files(&["pane/Cargo.lock"])),
            Ok(1)
        );
    }

    #[test]
    fn group_must_list_every_update_and_every_one_must_be_safe() {
        let title =
            "build(deps): bump the rust-dependencies group across 1 directory with 2 updates";
        let one = "Updates `base64` from 0.22.1 to 0.22.2\n";
        assert!(check_bumps(title, one, &files(&["pane/Cargo.lock"])).is_err());
        let both_ok =
            "Updates `base64` from 0.22.1 to 0.22.2\nUpdates `serde` from 1.0.1 to 1.2.0\n";
        assert_eq!(
            check_bumps(title, both_ok, &files(&["pane/Cargo.lock"])),
            Ok(2)
        );
        let one_major = "Updates `base64` from 0.22.1 to 0.22.2\nUpdates `toml` from 0.8.23 to 1.2.3+spec-1.1.0\n";
        assert!(check_bumps(title, one_major, &files(&["pane/Cargo.lock"])).is_err());
    }

    #[test]
    fn validates_patch_minor_and_rejects_breaking_bumps() {
        for (from, to) in [
            ("1.0.228", "1.0.229"),
            ("1.0.228", "1.1.0"),
            ("0.8.22", "0.8.23"),
            ("v4.1.0", "v4.2.2"),
        ] {
            assert!(
                validate_safe_semver_bump(&bump("p", from, to)).is_ok(),
                "{from} -> {to}"
            );
        }
        for (from, to) in [
            ("1.0.229", "2.0.0"),
            ("0.8.23", "0.9.0"),
            ("0.0.1", "0.0.2"),
            ("1.0.0", "1.0.1-alpha.1"),
            ("1.0.2", "1.0.1"),
            ("1.0.0", "1.0.1</li>"),
        ] {
            assert!(
                validate_safe_semver_bump(&bump("p", from, to)).is_err(),
                "{from} -> {to}"
            );
        }
    }

    #[test]
    fn detects_agents_md_pinned_dependencies() {
        assert!(matches_pinned_dependency("dioxus-web", &files(&["cahokia/Cargo.lock"])).is_some());
        assert!(matches_pinned_dependency("dioxus", &files(&["cookbook/Cargo.lock"])).is_none());
        assert!(
            matches_pinned_dependency("sycamore", &files(&["sparkhill/website/Cargo.lock"]))
                .is_some()
        );
        assert!(
            matches_pinned_dependency("sycamore_macro", &files(&["profiles/jimhillr/Cargo.lock"]))
                .is_some()
        );
        assert!(matches_pinned_dependency("terrars", &files(&["infra/Cargo.lock"])).is_some());
    }
}
