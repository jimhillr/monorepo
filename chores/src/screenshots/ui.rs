//! Which changed files change what people see, so their PR needs a
//! `## Screenshots` section (Jim, 2026-12-09; PR-001 in
//! `standards/docs/pull-requests.md`). Keep in step with the `ui` list in
//! `standards/scripts/pr-summary-check.sh`.
//!
//! It is a heuristic, and the check only warns: a PR whose UI files change
//! nothing visible says so with `None.` and a reason.

use crate::badges;

/// Styles, markup and front-end component files: UI wherever they are.
const UI_EXTENSIONS: [&str; 10] = [
    "css", "scss", "sass", "html", "htm", "tsx", "jsx", "svelte", "vue", "ftl",
];

/// Folders that hold an app's user interface: code, images and fonts in
/// one of them are UI.
const UI_DIRS: [&str; 14] = [
    "web",
    "webapp",
    "website",
    "www",
    "ui",
    "manage",
    "desktop",
    "mobile",
    "static",
    "public",
    "assets",
    "components",
    "design_system",
    "blue_eel",
];

/// Files in a UI folder that count: code, images and fonts, not manifests
/// such as `Cargo.toml` or `package.json`.
const UI_DIR_EXTENSIONS: [&str; 12] = [
    "rs", "ts", "js", "mjs", "svg", "png", "jpg", "jpeg", "webp", "gif", "ico", "woff2",
];

/// Folders whose files are tests or tooling even inside a UI folder.
const NOT_UI_DIRS: [&str; 5] = ["tests", "fixtures", "evals", "e2e", ".github"];

/// Whether a change to `path` (from the repo root) can change what users
/// see. Docs ([`badges::is_docs_file`]) never count.
pub fn is_ui_file(path: &str) -> bool {
    if badges::is_docs_file(path) {
        return false;
    }
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let name = name.to_ascii_lowercase();
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let dirs: Vec<&str> = dir.split('/').collect();
    if dirs.iter().any(|d| NOT_UI_DIRS.contains(d)) {
        return false;
    }
    UI_EXTENSIONS.contains(&ext)
        || (dirs.iter().any(|d| UI_DIRS.contains(d)) && UI_DIR_EXTENSIONS.contains(&ext))
}

/// The PR-001 warning for a PR that changes UI files but has no
/// screenshots: `None` when it changes none, or its `## Screenshots`
/// section has something in it (`None.` and a reason counts).
pub fn check(screenshots: Option<&str>, ui: &[String]) -> Option<String> {
    let first = ui.first()?;
    let text = screenshots.map_or("", str::trim);
    let placeholder = text.starts_with('<') && text.ends_with('>');
    if !text.is_empty() && !placeholder {
        return None;
    }
    let more = if ui.len() > 1 {
        format!(" and {} more", ui.len() - 1)
    } else {
        String::new()
    };
    Some(format!(
        "This PR changes what users see (`{first}`{more}), so it needs a \"## Screenshots\" \
         section with before and after screenshots (`chores screenshots`), or \"None.\" and \
         why nothing visible changes. See \"Screenshots\" in standards/docs/pull-requests.md."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_markup_and_app_folders_are_ui() {
        for path in [
            "cookbook/web/assets/styling/main.css",
            "bear_down/web/src/app.rs",
            "sponsor/static/index.html",
            "design_system/dioxus/src/button.rs",
            "pane/web/assets/logo.svg",
            "sparkhill/blue_eel/src/lib.rs",
            "cookbook/manage/src/main.rs",
            "jimhillr/www/src/main.rs",
            "me/i18n/en-US/main.ftl",
        ] {
            assert!(is_ui_file(path), "{path}");
        }
    }

    #[test]
    fn workers_tooling_tests_and_docs_are_not() {
        for path in [
            "bear_down/cloudflare/src/lib.rs",
            "chores/src/main.rs",
            "cookbook/web/Cargo.toml",
            "pane/web/package.json",
            "bear_down/web/tests/home.rs",
            "cookbook/web/README.md",
            "bear_down/docs/user/screens/home.png",
            ".github/workflows/web.yml",
        ] {
            assert!(!is_ui_file(path), "{path}");
        }
    }

    #[test]
    fn ui_prs_need_screenshots_or_a_reason() {
        let ui = vec!["a/web/x.css".to_string(), "a/web/y.rs".to_string()];
        let w = check(None, &ui).unwrap_or_default();
        assert!(w.contains("(`a/web/x.css` and 1 more)"), "{w}");
        assert!(check(Some("\n<Before and after.>\n"), &ui).is_some());
        assert!(check(Some("  \n"), &ui).is_some());
        assert!(check(Some("None. Only a class rename."), &ui).is_none());
        assert!(check(Some("| Page | Before | After |"), &ui).is_none());
        assert!(check(None, &[]).is_none());
    }
}
