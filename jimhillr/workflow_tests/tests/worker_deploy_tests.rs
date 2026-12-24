//! Tests for how the shared Worker deploy tasks read a project's
//! `wrangler.toml` (`standards/tasks/cloudflare-worker*.toml`).

use std::{fs, path::Path, process::Command};

/// A Worker with bindings of other kinds before its database.
const WRANGLER: &str = r#"
[assets]
binding = "ASSETS"

[[services]]
binding = "ACCOUNT"
service = "another-worker"

[[d1_databases]]
binding = "DB"
database_name = "a-database"

[[r2_buckets]]
binding = "FILES"
"#;

/// The line of `task`'s deploy that names the database's binding.
fn d1_binding_line(task: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = root.join("standards/tasks").join(task);
    let tasks: toml::Table = fs::read_to_string(&path).unwrap().parse().unwrap();
    let run = tasks["deploy"]["run"].as_str().unwrap();
    let mut lines = run
        .lines()
        .filter(|l| l.trim_start().starts_with("d1_binding="));
    let line = lines.next().unwrap().to_owned();
    assert_eq!(lines.next(), None, "{task} names the binding once");
    line
}

#[test]
fn migrations_go_to_the_database_whatever_is_bound_before_it() {
    for task in ["cloudflare-worker.toml", "cloudflare-worker-assets.toml"] {
        let dir = std::env::temp_dir().join(format!("{task}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("wrangler.toml"), WRANGLER).unwrap();
        let script = format!("{}\nprintf %s \"$d1_binding\"", d1_binding_line(task));
        let out = Command::new("bash")
            .args(["-c", &script])
            .current_dir(&dir)
            .output()
            .unwrap();
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), "DB", "{task}");
    }
}
