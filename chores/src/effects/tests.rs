use super::block::{BEGIN, END, extract};
use super::check::{check_configs, check_manifest, check_source};
use super::*;

const LIST_TEXT: &str = "# header\n# more\n\ndisallowed-methods = [\n  { path = \"std::fs::write\", reason = \"effect\" },\n]\n";

fn projects(baseline: &[&str]) -> Projects {
    let files: Vec<String> = [
        "a/Cargo.lock",
        "a/Cargo.toml",
        "a/src/lib.rs",
        "a/inner/clippy.toml",
        "b/Cargo.lock",
        "b/clippy.toml",
        "b/src/main.rs",
        "a/nested/Cargo.lock",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    Projects::from_files(&files, baseline.iter().map(ToString::to_string).collect())
}

#[test]
fn block_drops_the_header_and_has_markers() {
    let block = render_block(LIST_TEXT);
    assert!(block.starts_with(BEGIN));
    assert!(block.trim_end().ends_with(END));
    assert!(!block.contains("# header"));
    assert!(block.contains("std::fs::write"));
}

#[test]
fn merge_appends_then_replaces() {
    let block = render_block(LIST_TEXT);
    let first = merge("allow-unwrap-in-tests = true\n", &block).unwrap();
    assert!(first.starts_with("allow-unwrap-in-tests = true\n\n# effects:begin"));
    let newer = render_block(&LIST_TEXT.replace("write", "read"));
    let second = merge(&first, &newer).unwrap();
    assert_eq!(extract(&second), Some(newer.as_str()));
    assert!(second.starts_with("allow-unwrap-in-tests = true"));
    assert_eq!(merge("", &block).unwrap(), block);
}

#[test]
fn merge_refuses_a_projects_own_list() {
    let err = merge("disallowed-methods = []\n", &render_block(LIST_TEXT)).unwrap_err();
    assert!(err.to_string().contains("disallowed-methods"));
}

#[test]
fn owner_is_the_deepest_project() {
    let p = projects(&[]);
    assert_eq!(p.owner("a/nested/src/x.rs"), Some("a/nested"));
    assert_eq!(p.owner("a/src/lib.rs"), Some("a"));
    assert_eq!(p.owner("ab/x.rs"), None);
}

#[test]
fn config_files_cover_each_checked_project_and_inner_configs() {
    let p = projects(&["b"]);
    assert_eq!(
        p.config_files(),
        vec![
            "a/clippy.toml",
            "a/inner/clippy.toml",
            "a/nested/clippy.toml"
        ]
    );
}

#[test]
fn sec_010_flags_missing_stale_and_baseline_drift() {
    let p = projects(&["b", "gone"]);
    let block = render_block(LIST_TEXT);
    let good = format!("x = 1\n\n{block}");
    let read = |f: &str| -> Option<String> {
        match f {
            "a/clippy.toml" | "b/clippy.toml" => Some(good.clone()),
            "a/inner/clippy.toml" => Some("x = 1\n".into()),
            _ => None,
        }
    };
    let found = check_configs(&p, &block, &read);
    let places: Vec<(&str, &str)> = found
        .iter()
        .map(|f| (f.place.as_str(), f.message.split(':').next().unwrap_or("")))
        .collect();
    assert_eq!(found.len(), 4, "{found:?}");
    assert!(places.contains(&("a/inner/clippy.toml", "has no effect list")));
    assert!(places.contains(&("a/nested/clippy.toml", "missing")));
    assert!(
        found
            .iter()
            .any(|f| f.message.contains("`gone` is not a Rust project"))
    );
    assert!(
        found
            .iter()
            .any(|f| f.message.contains("`b` carries the effect list now"))
    );
}

#[test]
fn sec_011_wants_expect_with_a_reason_on_an_item() {
    let good = "#[expect(\n    clippy::disallowed_methods,\n    reason = \"reads config\"\n)]\nfn f() {}\n";
    assert_eq!(check_source("a.rs", good), []);
    let commented = "// #[allow(clippy::disallowed_methods)]\n";
    assert_eq!(check_source("a.rs", commented), []);
    let allow = "#[allow(clippy::disallowed_types)]\nfn f() {}\n";
    assert!(
        check_source("a.rs", allow)[0]
            .message
            .contains("not `allow`")
    );
    let no_reason = "#[expect(clippy::disallowed_methods)]\nfn f() {}\n";
    assert!(
        check_source("a.rs", no_reason)[0]
            .message
            .contains("reason")
    );
    let inner = "#![expect(clippy::disallowed_methods, reason = \"all\")]\n";
    let found = check_source("a.rs", inner);
    assert_eq!(found[0].place, "a.rs:1");
    assert!(found[0].message.contains("#![...]"));
}

#[test]
fn sec_011_flags_lint_levels_in_manifests() {
    let text = "[lints.clippy]\n# disallowed_methods stays on\ndisallowed_methods = \"allow\"\n";
    let found = check_manifest("a/Cargo.toml", text);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].place, "a/Cargo.toml:3");
}

const DIFF: &str = "\
diff --git a/a/src/lib.rs b/a/src/lib.rs
--- a/a/src/lib.rs
+++ b/a/src/lib.rs
@@ -3,1 +3,0 @@
-#[expect(clippy::disallowed_methods, reason = \"old\")]
@@ -10,0 +12,5 @@
+#[expect(
+    clippy::disallowed_methods,
+    reason = \"calls home\"
+)]
+extern \"C\" {
diff --git a/b/src/main.rs b/b/src/main.rs
--- a/b/src/main.rs
+++ b/b/src/main.rs
@@ -1,0 +2,2 @@
+    let _ = std::fs::read_to_string(\"x\");
+    let y = 1;
diff --git a/standards/effects/clippy.toml b/standards/effects/clippy.toml
--- a/standards/effects/clippy.toml
+++ b/standards/effects/clippy.toml
@@ -20,1 +20,0 @@
-  { path = \"std::fs::write\", reason = \"effect\" },
diff --git a/standards/effects/baseline.toml b/standards/effects/baseline.toml
--- a/standards/effects/baseline.toml
+++ b/standards/effects/baseline.toml
@@ -4,0 +5,1 @@
+  \"a\",
diff --git a/a/Cargo.toml b/a/Cargo.toml
--- a/a/Cargo.toml
+++ b/a/Cargo.toml
@@ -9,0 +10,1 @@
+disallowed_methods = \"allow\"
diff --git a/a/clippy.toml b/a/clippy.toml
deleted file mode 100644
--- a/a/clippy.toml
+++ /dev/null
@@ -1,2 +0,0 @@
-# effects:begin
-# effects:end
";

#[test]
fn diff_sorts_sites_and_weakenings() {
    let report = parse_diff(DIFF, &projects(&["b"]));
    let added: Vec<_> = report
        .added
        .iter()
        .map(|s| (s.place.as_str(), s.what.as_str()))
        .collect();
    assert_eq!(added[0], ("a/src/lib.rs:13", "calls home"));
    assert_eq!(added[1].0, "a/src/lib.rs:16");
    assert_eq!(added.len(), 2, "{added:?}");
    assert_eq!(report.removed[0].place, "a/src/lib.rs:3");
    assert_eq!(report.removed[0].what, "old");
    assert_eq!(report.unchecked.len(), 1);
    assert_eq!(report.unchecked[0].place, "b/src/main.rs:2");
    let weak: Vec<&str> = report.weakened.iter().map(|s| s.place.as_str()).collect();
    assert_eq!(
        weak,
        vec![
            "standards/effects/clippy.toml:20",
            "standards/effects/baseline.toml:5",
            "a/Cargo.toml:10",
            "a/clippy.toml:1"
        ]
    );
    assert!(report.needs_human());
    let md = report.render();
    assert!(md.contains("New effect sites (needs Jim)"));
    assert!(md.contains("| `a/src/lib.rs:13` | calls home |"));
}

#[test]
fn an_empty_diff_needs_nobody() {
    let report = parse_diff("", &projects(&[]));
    assert!(!report.needs_human());
    assert!(report.render().contains("No effect sites"));
}

#[test]
fn one_attribute_naming_both_lints_is_one_site() {
    let diff = "+++ b/a/src/lib.rs\n@@ -1,0 +1,4 @@\n+#[expect(\n+    clippy::disallowed_methods,\n+    clippy::disallowed_types,\n+    reason = \"both\"\n";
    let report = parse_diff(diff, &projects(&[]));
    assert_eq!(report.added.len(), 1, "{:?}", report.added);
    assert_eq!(report.added[0].place, "a/src/lib.rs:2");
}
