use super::*;

/// A repository with two commits, the newest holding `files`, in a fresh folder.
fn commit(name: &str, files: &[(&str, &str)]) -> (PathBuf, gix::Repository, ObjectId) {
    let dir = std::env::temp_dir().join(format!("job-runner-ev-{name}-{}", std::process::id()));
    clean(&dir);
    let repo = gix::init_bare(dir.join("repo")).unwrap();
    let mut editor = repo.edit_tree(repo.empty_tree().id).unwrap();
    for (path, text) in files {
        let blob = repo.write_blob(text).unwrap();
        editor
            .upsert(*path, gix::object::tree::EntryKind::Blob, blob)
            .unwrap();
    }
    let tree = editor.write().unwrap();
    let who = gix::actor::SignatureRef {
        name: "Test".into(),
        email: "test@example.com".into(),
        time: "0 +0000",
    };
    let empty = repo.empty_tree().id;
    let none = Vec::<ObjectId>::new();
    let first = repo
        .commit_as(who, who, "refs/heads/run", "first", empty, none)
        .unwrap();
    let id = repo
        .commit_as(who, who, "refs/heads/run", "files", tree, [first])
        .unwrap()
        .detach();
    (dir, repo, id)
}

#[expect(clippy::disallowed_methods, reason = "deletes the test's folder")]
fn clean(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

/// A stand-in for `evals`: runs `body` in the run's folder.
#[expect(
    clippy::disallowed_methods,
    reason = "writes a throwaway script under the temp folder"
)]
fn stand_in(dir: &Path, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let path = dir.join("fake-evals");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

const FILES: &[(&str, &str)] = &[
    ("pane/evals.toml", "x"),
    ("pane/mise.toml", "x"),
    ("pane/src/main.rs", "x"),
    ("pane/docs/requirements.md", "x"),
    ("cookbook/docs/requirements/COOK-001.md", "x"),
    ("pane/api/v1/wrangler.toml", "x"),
    ("reliability/docs/backups/inventory.md", "x"),
    ("infra/src/stacks/zones.rs", "x"),
    ("pane/docs/project.toml", "x"),
    ("pane/docs/public.toml", "x"),
    ("sponsor/apps.toml", "x"),
    ("psy_ents/site/books.toml", "x"),
    ("psy_ents/site/books/v4/kite.zip", "x"),
    ("psy_ents/v4/manuscripts/books.json", "x"),
    ("psy_ents/v1/manuscripts/01-kite.md", "x"),
];

#[test]
fn observe_keeps_earlier_results_and_adds_the_new_ones() {
    let (dir, repo, id) = commit("observe", FILES);
    let program = stand_in(
        &dir,
        "/bin/cat earlier.jsonl >observed.jsonl; echo new >>observed.jsonl; echo \"$@\"; \
         /usr/bin/find main -type f; /bin/cat log/*",
    );
    let (made, said) = observe(&repo, id, Some("old\n"), &dir.join("files"), &program).unwrap();
    assert_eq!(made, "old\nnew\n");
    assert!(said.contains(&format!("observe --root main --commit {id}")));
    assert!(said.contains("main/pane/docs/requirements.md"));
    assert!(said.contains("main/cookbook/docs/requirements/COOK-001.md"));
    for path in [
        "pane/api/v1/wrangler.toml",
        "reliability/docs/backups/inventory.md",
        "infra/src/stacks/zones.rs",
        "pane/docs/project.toml",
        "pane/docs/public.toml",
        "sponsor/apps.toml",
        "psy_ents/site/books.toml",
        "psy_ents/site/books/v4/kite.zip",
        "psy_ents/v4/manuscripts/books.json",
        "psy_ents/v1/manuscripts/01-kite.md",
    ] {
        assert!(said.contains(path), "a check reads {path}: {said}");
    }
    assert!(said.contains("--live-tests /live-tests"), "{said}");
    // Both commits, as git keeps them.
    assert_eq!(said.matches("author Test <test@example.com>").count(), 2);
    assert!(
        said.contains("--log log") && said.contains("\n\nfirst"),
        "{said}"
    );
    assert!(
        !said.contains("main.rs"),
        "only the files evals reads: {said}"
    );
    clean(&dir);
}

#[test]
fn a_first_run_starts_from_no_results() {
    let (dir, repo, id) = commit("first", FILES);
    let program = stand_in(&dir, "/bin/cat earlier.jsonl >observed.jsonl");
    let (made, _) = observe(&repo, id, None, &dir.join("files"), &program).unwrap();
    assert_eq!(made, "");
    clean(&dir);
}

#[test]
fn a_failed_observe_is_an_error_with_its_reason() {
    let (dir, repo, id) = commit("fails", FILES);
    let program = stand_in(
        &dir,
        "echo x >observed.jsonl; echo 'no live check passed' >&2; exit 1",
    );
    let why = observe(&repo, id, None, &dir.join("files"), &program).unwrap_err();
    assert!(why.contains("no live check passed"), "{why}");
    // One that writes nothing, and one that isn't there.
    let silent = stand_in(&dir, "exit 0");
    let why = observe(&repo, id, None, &dir.join("none"), &silent).unwrap_err();
    assert!(why.contains("reading observed.jsonl"), "{why}");
    let gone = dir.join("not-there");
    let why = observe(&repo, id, None, &dir.join("gone"), &gone).unwrap_err();
    assert!(why.contains("starting"), "{why}");
    clean(&dir);
}

#[test]
fn a_file_too_big_for_the_next_run_is_refused() {
    let (dir, repo, id) = commit("big", FILES);
    let program = stand_in(
        &dir,
        &format!(
            "/usr/bin/head -c {} /dev/zero >observed.jsonl",
            MAX_EARLIER + 1
        ),
    );
    let why = observe(&repo, id, None, &dir.join("files"), &program).unwrap_err();
    assert!(why.contains("over the"), "{why}");
    clean(&dir);
}

#[test]
fn a_commit_without_evals_is_an_error() {
    let (dir, repo, id) = commit("empty", &[("README.md", "x")]);
    let program = stand_in(&dir, "exit 0");
    let why = observe(&repo, id, None, &dir.join("files"), &program).unwrap_err();
    assert!(why.contains("has no evals"), "{why}");
    clean(&dir);
}

#[test]
fn verdicts_read_the_branch_and_the_live_checks() {
    let (dir, repo, id) = commit("verdicts", FILES);
    let program = stand_in(
        &dir,
        "echo \"$@\"; /bin/cat branch/results/pane/2026-12.jsonl observed.jsonl",
    );
    let results = [("results/pane/2026-12.jsonl".into(), "stored\n".into())];
    let files = dir.join("files");
    let said = verdicts((&repo, id), &results, "live\n", &files, &program).unwrap();
    assert_eq!(
        said,
        "verdicts --root main --dir branch --observed observed.jsonl --json\nstored\nlive\n"
    );
    let fails = stand_in(&dir, "echo 'bad line 3' >&2; exit 1");
    let why = verdicts((&repo, id), &results, "", &files, &fails).unwrap_err();
    assert!(why.contains("bad line 3"), "{why}");
    clean(&dir);
}

#[test]
fn a_path_out_of_the_folder_is_refused() {
    for path in ["../x", "/etc/x", "a/../../x"] {
        assert!(inside(Path::new("/tmp/run"), path).is_err(), "{path}");
    }
}

/// Every site with Rust live tests has them in the image, and a change to
/// them builds a new one. Without this the daily check would find no program,
/// or an old one.
#[test]
#[expect(clippy::disallowed_methods, reason = "reads the repo's own files")]
fn the_image_carries_every_sites_live_tests() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let read = |path: &str| std::fs::read_to_string(repo.join(path)).unwrap();
    let dockerfile = read("operate/job_runner/container/Dockerfile");
    let built = dockerfile
        .lines()
        .find_map(|l| l.trim().strip_prefix("for crate in ")?.split_once(';'))
        .map(|(crates, _)| crates.split(' ').collect::<Vec<_>>())
        .unwrap();
    let watched = [
        ("operate/job_runner/mise.toml", "../.."),
        ("operate/job_runner/container/mise.toml", "../../.."),
    ];
    let mut sites = Vec::new();
    for project in std::fs::read_dir(&repo).unwrap().flatten() {
        let Ok(subs) = std::fs::read_dir(project.path()) else {
            continue;
        };
        for sub in subs.flatten() {
            let settings = std::fs::read_to_string(sub.path().join("mise.toml"));
            let Some(folder) = settings.unwrap_or_default().lines().find_map(|line| {
                let folder = line.strip_prefix("LIVE_TESTS_DIR = \"")?;
                Some(folder.trim_end_matches('"').to_string())
            }) else {
                continue;
            };
            // `../www` beside the sub-project, or `.` for its own.
            let sub = sub.file_name().to_string_lossy().into_owned();
            let folder = folder.strip_prefix("../").unwrap_or(&sub);
            sites.push(format!(
                "{}/{folder}",
                project.file_name().to_string_lossy()
            ));
        }
    }
    sites.sort();
    assert_eq!(
        built, sites,
        "the Dockerfile builds every site's live tests"
    );
    for (file, up) in watched {
        let settings = read(file);
        for site in &sites {
            let line = format!("# affected-by: {up}/{site}\n");
            assert!(settings.contains(&line), "{file} has no {line}");
        }
    }
}

/// The daily checkout holds the words and the pictures of every book edition
/// in the repo, wherever they are kept. Without this, moving them would fail
/// the Psy-Ents live tests with the site itself fine.
#[test]
#[expect(clippy::disallowed_methods, reason = "reads the repo's own files")]
fn the_daily_checkout_has_every_book() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let list = std::fs::read_to_string(repo.join("psy_ents/site/books.toml")).unwrap();
    let mut folders = vec!["psy_ents/site/books".to_string()];
    for edition in list
        .lines()
        .filter(|l| l.starts_with("editions"))
        .flat_map(|l| l.split('"').skip(1).step_by(2))
    {
        folders.push(format!("psy_ents/{edition}/manuscripts"));
    }
    assert!(folders.len() > 1, "books.toml names its editions");
    let mut packs = 0;
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(repo.join(&folder)).unwrap().flatten() {
            let path = format!("{folder}/{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                folders.push(path);
                continue;
            }
            assert!(is_live_test_file(&path), "{path}");
            packs += usize::from(folder.starts_with("psy_ents/site/books/"));
        }
    }
    assert!(packs > 0, "the site has picture packs");
}
