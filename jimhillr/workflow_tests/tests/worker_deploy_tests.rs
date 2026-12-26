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

/// Runs the assets deploy's first-admin block with a stand-in `wrangler`
/// that keeps what it was given, and returns the log and what it kept.
fn first_admin_block(env: &[(&str, &str)]) -> (String, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let path = root.join("standards/tasks/cloudflare-worker-assets.toml");
    let tasks: toml::Table = fs::read_to_string(path).unwrap().parse().unwrap();
    let run = tasks["deploy"]["run"].as_str().unwrap();
    let start = run.find("if [ -n \"${AUTHZ_IN_APP_ADMINS:-}\" ]").unwrap();
    let end = start + run[start..].find("\nfi\n").unwrap() + 4;
    let script = format!(
        "wrangler() {{ printf '%s=' \"$*\" >&2; cat >&2; }}\n{}",
        &run[start..end]
    );
    let out = Command::new("bash")
        .args(["-c", &script])
        .env_remove("AUTHZ_IN_APP_ADMINS")
        .env_remove("AUTHZ_BOOTSTRAP_ADMIN")
        .envs(env.iter().copied())
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = |bytes| String::from_utf8_lossy(bytes).into_owned();
    (text(&out.stdout), text(&out.stderr))
}

#[test]
fn only_an_app_with_in_app_admins_gets_the_first_admins_account_id() {
    let account = ("AUTHZ_BOOTSTRAP_ADMIN", "auth0|first");
    let opted_in = ("AUTHZ_IN_APP_ADMINS", "1");
    assert_eq!(
        first_admin_block(&[account]),
        (String::new(), String::new())
    );

    let (log, kept) = first_admin_block(&[account, opted_in]);
    assert_eq!(kept, "secret put AUTHZ_BOOTSTRAP_ADMIN=auth0|first");
    assert!(!log.contains("auth0|first"), "{log}");

    let (log, kept) = first_admin_block(&[opted_in]);
    assert!(log.contains("::warning::"), "{log}");
    assert_eq!(kept, "");
}
