//! When each setting made by hand is due, from a fixture's manifest and
//! answers.

use std::fs;

use pane_snapshot::{repo, settings};

mod common;
use common::FixtureRepo;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const MANIFEST: &str = r#"
[[setting]]
id = "connectors"
vendor = "Claude"
where = "Settings > Connectors"
expect = "GitHub is connected."
why = "Agents can't open pull requests without it."
every = "30d"

[[setting]]
id = "billing"
vendor = "Cloudflare"
where = "Billing"
expect = "The budget alert is on."
why = "Nobody hears about a surprise bill."
every = "90d"
"#;

fn write(repo: &FixtureRepo, file: &str, text: &str) -> std::io::Result<()> {
    let path = repo.0.join(file);
    fs::create_dir_all(path.parent().ok_or(std::io::ErrorKind::NotFound)?)?;
    fs::write(path, text)
}

#[test]
fn a_setting_is_due_its_period_after_the_last_ok() -> TestResult {
    let repo = FixtureRepo::new("settings_due")?;
    assert!(settings::all(&repo.0)?.is_empty(), "no manifest, none");

    write(&repo, "standards/settings.toml", MANIFEST)?;
    let never = settings::all(&repo.0)?;
    assert!(never.iter().all(|s| s.due.is_none() && s.last.is_none()));

    let answers = concat!(
        r#"{"setting":"connectors","status":"fail","note":"signed out","at":"2026-12-01T09:00:00Z","by":"jim"}"#,
        "\n",
        r#"{"setting":"connectors","status":"pass","note":"ok","at":"2026-12-02T09:00:00Z","by":"jim"}"#,
        "\n",
        r#"{"setting":"billing","status":"fail","note":"alert is off","at":"2026-12-03T09:00:00Z","by":"jim"}"#,
        "\n",
    );
    write(&repo, "standards/settings-checks.jsonl", answers)?;
    let built = repo::build(&repo.0, "abc", "2026-12-26T12:00:00Z")?.settings;
    let (connectors, billing) = (&built[0], &built[1]);
    assert_eq!(connectors.due.as_deref(), Some("2027-01-01"));
    assert_eq!(connectors.last_label(), "Last ok 2026-12-02");
    assert_eq!(connectors.place, "Settings > Connectors");
    // What was wrong is due until somebody says it is right.
    assert_eq!((billing.due.as_deref(), billing.every_days), (None, 90));
    assert_eq!(billing.last_label(), "Not ok 2026-12-03: alert is off");
    Ok(())
}

#[test]
fn a_setting_with_its_own_human_task_isnt_asked_twice() -> TestResult {
    let repo = FixtureRepo::new("settings_asked")?;
    write(&repo, "standards/settings.toml", MANIFEST)?;
    write(
        &repo,
        "issues/human/settings-check-billing.md",
        "---\n---\n",
    )?;
    let ids: Vec<_> = settings::all(&repo.0)?.into_iter().map(|s| s.id).collect();
    assert_eq!(ids, ["connectors"]);
    Ok(())
}

#[test]
fn a_bad_line_fails_the_snapshot_and_says_where() -> TestResult {
    let repo = FixtureRepo::new("settings_bad")?;
    write(&repo, "standards/settings.toml", MANIFEST)?;
    write(&repo, "standards/settings-checks.jsonl", "\n{}\n")?;
    let err = settings::all(&repo.0).err().unwrap_or_default();
    assert!(
        err.starts_with("standards/settings-checks.jsonl:2: "),
        "{err}"
    );
    write(&repo, "standards/settings.toml", "[[setting]]\nvalue = 1\n")?;
    let err = settings::all(&repo.0).err().unwrap_or_default();
    assert!(err.starts_with("standards/settings.toml: "), "{err}");
    Ok(())
}
