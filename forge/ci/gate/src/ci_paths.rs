//! Which changes get no CI (forge decision 0024): the merge gate's copy of
//! the `paths:` filter in `.github/workflows/pull-request-ci.yml` and
//! `push-main.yml`. GitHub starts no run for a change the filter leaves
//! out, so the gate must know not to wait for one. The three lists are the
//! same, and each document code reads is on them
//! (`jimhillr/workflow_tests/tests/docs_only_ci_tests.rs`).

use crate::policy::glob;

/// The filter, in order: the last pattern that matches a file decides, and
/// `!` means no CI for it.
pub const CI_PATHS: &[&str] = &[
    "**",
    "!**/issues/**/*.md",
    "!**/docs/**/*.md",
    "!**/AGENTS.md",
    "!**/CONTRIBUTING.md",
    "!**/README.md",
    // Read by a build, a test or an eval.
    ".github/**",
    "**/tests/**",
    "**/fixtures/**",
    "**/requirements.md",
    "**/docs/requirements/**",
    "**/docs/privacy/**",
    "**/docs/user/**",
    "docs/reviews/**",
    "infra/docs/domains/**",
    "AGENTS.md",
    "README.md",
    "bear_down/docs/team-cries.md",
    "cahokia/cloudflare/README.md",
    "design_system/docs/contrast.md",
    "sparkhill/docs/tracing-scorecard.md",
    "standards/docs/naming.md",
    "standards/docs/project-isolation.md",
    "standards/docs/runbooks/blue-eel-parent-outside-the-account.md",
];

/// Whether CI runs for a change to `path`.
#[must_use]
pub fn runs_ci(path: &str) -> bool {
    CI_PATHS.iter().fold(false, |runs, pattern| {
        let (matched, yes) = match pattern.strip_prefix('!') {
            Some(p) => (glob(p, path), false),
            // As GitHub reads it: no `/` means the top of the repo, where `glob`
            // would match the name in every folder.
            None if !pattern.contains('/') => (*pattern == "**" || *pattern == path, true),
            None => (glob(pattern, path), true),
        };
        if matched { yes } else { runs }
    })
}

/// Whether a change to exactly these files gets no CI. A change that lists
/// no files isn't one: nothing is known about it.
#[must_use]
pub fn no_ci<S: AsRef<str>>(paths: &[S]) -> bool {
    !paths.is_empty() && !paths.iter().any(|p| runs_ci(p.as_ref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_dos_plans_and_decisions_get_no_ci() {
        assert!(no_ci(&[
            "forge/issues/a.md",
            "issues/human/b.md",
            "sparkhill/blue_eel/issues/c.md",
            "forge/docs/decisions/0024-x.md",
            "standards/docs/ci.md",
            "forge/AGENTS.md",
            "forge/merger/README.md",
        ]));
    }

    #[test]
    fn one_other_file_brings_ci_back() {
        for path in [
            "forge/merger/src/hub.rs",
            "cookbook/docs/cost.toml",
            "cookbook/docs/requirements.md",
            "cookbook/docs/requirements/COOK-001.md",
            "cookbook/docs/requirements/README.md",
            "cookbook/docs/user/README.md",
            "cookbook/content/recipes/soup.md",
            "pane/snapshot/tests/fixtures/repo/app/issues/a.md",
            ".github/pull_request_template.md",
            ".agents/skills/x/SKILL.md",
            "AGENTS.md",
            "README.md",
            "cahokia/cloudflare/README.md",
            "forge/issues/script.sh",
        ] {
            assert!(runs_ci(path), "{path}");
            assert!(!no_ci(&["forge/issues/a.md", path]), "{path}");
        }
    }

    #[test]
    fn a_change_with_no_files_is_not_docs() {
        assert!(!no_ci::<&str>(&[]));
    }
}
