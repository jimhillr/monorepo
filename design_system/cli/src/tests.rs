//! Tests that drive the CLI's `render` and `check` commands end to end, on
//! the real token files, in a scratch copy of the repo layout so nothing in
//! the checkout is written.

use super::{load, parse_args, run};
use std::fs;
use std::path::{Path, PathBuf};

/// The real `design_system` directory.
fn real_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), &target).unwrap();
        }
    }
}

/// A scratch repo: `<root>/design_system` with the real tokens and element
/// CSS, and `<root>/standards/docs/reset.css`. Returns the `design_system`
/// directory; its parent is the repo.
fn scratch(name: &str) -> PathBuf {
    let root =
        std::env::temp_dir().join(format!("design_system_cli-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let dir = root.join("design_system");
    copy_dir(&real_dir().join("tokens"), &dir.join("tokens"));
    copy_dir(&real_dir().join("css"), &dir.join("css"));
    let docs = root.join("standards/docs");
    fs::create_dir_all(&docs).unwrap();
    fs::copy(
        real_dir().join("../standards/docs/reset.css"),
        docs.join("reset.css"),
    )
    .unwrap();
    dir
}

/// Writes `<repo>/<app>/design/theme.toml`: bear_down's real theme (with
/// its team variants), edited by `edit`.
fn app_theme(dir: &Path, app: &str, edit: impl Fn(String) -> String) {
    let source = fs::read_to_string(real_dir().join("../bear_down/web/design/theme.toml")).unwrap();
    let design = dir.parent().unwrap().join(app).join("design");
    fs::create_dir_all(&design).unwrap();
    fs::write(design.join("theme.toml"), edit(source)).unwrap();
}

fn args(dir: &Path, extra: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = extra.iter().map(ToString::to_string).collect();
    out.push("--dir".into());
    out.push(dir.display().to_string());
    out
}

fn read(path: PathBuf) -> String {
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

#[test]
fn rejects_bad_arguments() {
    let err = |a: &[&str]| {
        parse_args(a.iter().map(ToString::to_string))
            .err()
            .unwrap_or_default()
    };
    assert!(err(&[]).starts_with("usage:"));
    assert!(err(&["deploy"]).starts_with("usage:"));
    assert_eq!(err(&["check", "--app"]), "--app needs a directory");
    assert_eq!(err(&["check", "--dir"]), "--dir needs a path");
    assert_eq!(err(&["check", "--force"]), "unknown argument \"--force\"");
    assert!(err(&["check", "--dir", "/no/such/design_system"]).contains("/no/such"));
}

#[test]
fn parses_app_and_dir() {
    let a = parse_args(args(&real_dir(), &["render", "--app", "bear_down/web"])).unwrap();
    assert_eq!(a.command, "render");
    assert_eq!(a.app.as_deref(), Some("bear_down/web"));
    assert!(a.dir.join("tokens/base.toml").is_file());
}

/// The committed outputs (dist/, palette/src/generated.rs,
/// docs/contrast.md, every app's design/theme.css) are what the tokens
/// render to, and every theme passes its contrast checks.
#[test]
fn committed_outputs_are_current() {
    assert_eq!(run(args(&real_dir(), &["check"])), Ok(true));
}

#[test]
fn render_writes_every_output_and_check_then_passes() {
    let dir = scratch("render");
    app_theme(&dir, "game", |t| {
        t.replace(
            "extends = \"stadium\"",
            "extends = \"stadium\"\nrust = true",
        )
    });
    assert_eq!(
        run(args(&dir, &["check"])),
        Ok(false),
        "nothing rendered yet"
    );
    assert_eq!(run(args(&dir, &["render"])), Ok(true));
    assert_eq!(run(args(&dir, &["check"])), Ok(true));

    // The standard outputs: one CSS block per theme, JSON and Rust for each.
    let tokens = read(dir.join("dist/tokens.css"));
    for theme in ["jimhillr", "earthy", "stadium", "gamey"] {
        assert!(
            tokens.contains(&format!("[data-theme=\"{theme}\"]")),
            "{theme}"
        );
    }
    let json: serde_json::Value =
        serde_json::from_str(&read(dir.join("dist/tokens.json"))).unwrap();
    assert!(json.get("$description").is_some());
    let palette = read(dir.join("palette/src/generated.rs"));
    assert!(palette.starts_with("// @generated"));
    assert!(palette.contains("pub struct Tokens"));

    // base.css is the reset, the element styles, the icons, the runway bar,
    // then the seasonal touch; dioxus gets copies.
    let base = read(dir.join("dist/base.css"));
    let reset = read(dir.join("../standards/docs/reset.css"));
    assert!(base.contains(&reset));
    assert!(base.find(&reset) < base.find(&read(dir.join("css/elements.css"))));
    assert!(
        base.find(&read(dir.join("css/elements.css")))
            < base.find(&read(dir.join("css/icons.css")))
    );
    assert!(
        base.find(&read(dir.join("css/icons.css"))) < base.find(&read(dir.join("css/health.css")))
    );
    assert!(
        base.find(&read(dir.join("css/health.css")))
            < base.find(&read(dir.join("css/seasons.css")))
    );
    assert_eq!(read(dir.join("dioxus/assets/tokens.css")), tokens);
    assert_eq!(read(dir.join("dioxus/assets/base.css")), base);

    // The app theme: CSS with its variants, and Rust because it asked.
    let css = read(dir.join("../game/design/theme.css"));
    assert!(css.contains("[data-theme=\"bears\"]"));
    assert!(css.contains("data-variant=\"ari\""));
    let rs = read(dir.join("../game/design/theme.rs"));
    assert!(rs.contains("bears") || rs.contains("BEARS"));

    // The report lists the standard themes, the app theme and its variants.
    let report = read(dir.join("docs/contrast.md"));
    assert!(report.starts_with("# Contrast report"));
    assert!(report.contains("## Stadium"));
    assert!(report.contains("the game app theme, extends stadium"));
    assert!(report.contains("(`bears` variant `ari`)"));
}

#[test]
fn check_reports_stale_and_missing_outputs() {
    let dir = scratch("stale");
    assert_eq!(run(args(&dir, &["render"])), Ok(true));
    fs::write(dir.join("dist/tokens.css"), "/* edited by hand */").unwrap();
    assert_eq!(run(args(&dir, &["check"])), Ok(false));
    assert_eq!(run(args(&dir, &["render"])), Ok(true));
    fs::remove_file(dir.join("docs/contrast.md")).unwrap();
    assert_eq!(run(args(&dir, &["check"])), Ok(false));
    assert_eq!(run(args(&dir, &["render"])), Ok(true));
    assert_eq!(run(args(&dir, &["check"])), Ok(true));
}

#[test]
fn app_flag_limits_the_run_to_one_app() {
    let dir = scratch("one-app");
    app_theme(&dir, "game", |t| t);
    app_theme(&dir, "other", |t| t);
    assert_eq!(run(args(&dir, &["render", "--app", "game"])), Ok(true));
    assert!(dir.join("../game/design/theme.css").is_file());
    assert!(!dir.join("../other/design/theme.css").exists());
    assert!(
        !dir.join("dist/tokens.css").exists(),
        "standard outputs skipped"
    );
    assert_eq!(run(args(&dir, &["check", "--app", "game"])), Ok(true));
    assert_eq!(run(args(&dir, &["check", "--app", "other"])), Ok(false));
    assert!(run(args(&dir, &["check", "--app", "missing"])).is_err());
}

#[test]
fn an_app_theme_must_extend_a_standard_theme() {
    let dir = scratch("no-extends");
    app_theme(&dir, "game", |t| t.replace("extends = \"stadium\"", ""));
    let repo = dir.parent().unwrap();
    let state = load(&dir, repo, Some("game")).unwrap();
    assert!(state.apps.is_empty());
    assert!(
        state
            .problems
            .iter()
            .any(|p| p.starts_with("game/design/theme.toml: an app theme must name")),
        "{:?}",
        state.problems
    );
    // render still writes what it can and only warns; check fails.
    assert_eq!(run(args(&dir, &["render", "--app", "game"])), Ok(true));
    assert_eq!(run(args(&dir, &["check", "--app", "game"])), Ok(false));
}

#[test]
fn low_contrast_app_colors_fail_the_check() {
    let dir = scratch("contrast");
    // Text the same navy as the dark background it sits on.
    app_theme(&dir, "game", |t| {
        t.replacen("text = \"navy\"", "text = \"#f4f6fa\"", 1)
    });
    let repo = dir.parent().unwrap();
    let state = load(&dir, repo, Some("game")).unwrap();
    assert!(
        state.problems.iter().any(|p| p.contains("bears")),
        "{:?}",
        state.problems
    );
    assert_eq!(run(args(&dir, &["render", "--app", "game"])), Ok(true));
    assert_eq!(run(args(&dir, &["check", "--app", "game"])), Ok(false));
}

#[test]
fn a_broken_standard_theme_is_reported_not_rendered() {
    let dir = scratch("broken-theme");
    let path = dir.join("tokens/themes/airy.toml");
    let text = read(path.clone());
    // Drop the light scheme's text color.
    let broken: String = text
        .lines()
        .filter(|l| !l.trim_start().starts_with("text ="))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(broken, text, "airy sets a text color");
    fs::write(&path, broken).unwrap();
    let repo = dir.parent().unwrap();
    let state = load(&dir, repo, None).unwrap();
    assert!(state.themes.iter().all(|(n, _, _)| n != "airy"));
    assert!(
        state
            .problems
            .iter()
            .any(|p| p.starts_with("tokens/themes/airy.toml: ")),
        "{:?}",
        state.problems
    );
}

#[test]
fn a_missing_reset_is_an_error() {
    let dir = scratch("no-reset");
    fs::remove_file(dir.join("../standards/docs/reset.css")).unwrap();
    let err = run(args(&dir, &["check"])).unwrap_err();
    assert!(err.contains("reset.css"), "{err}");
}
