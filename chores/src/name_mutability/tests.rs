use super::ids::{self, ResourceId};
use super::records::{self, RecordFile};
use super::scan::{FixedName, Resource, fixed_names};
use super::*;

const ID: &str = "jhr-db-p1-k7m2x9qa";

fn name(file: &str, resource: Resource, name: &str) -> FixedName {
    FixedName {
        file: file.into(),
        resource,
        name: name.into(),
    }
}

fn record(path: &str, body: &str) -> RecordFile {
    records::parse(path, body)
}

fn db_record(id: &str) -> String {
    format!("id = \"{id}\"\ntype = \"db\"\nlifecycle = \"p1\"\npurpose = \"picks\"\n")
}

fn rules(report: &Report) -> Vec<&'static str> {
    report.findings.iter().map(|f| f.rule).collect()
}

#[test]
fn parses_a_resource_id() {
    assert_eq!(
        ids::parse(ID),
        Ok(ResourceId {
            kind: "db".into(),
            lifecycle: "p1".into(),
            random: "k7m2x9qa".into(),
        })
    );
    assert_eq!(ids::parse(ID).unwrap().to_string(), ID);
}

#[test]
fn rejects_malformed_ids() {
    for (bad, rule) in [
        ("jimhillr-bear-down", "NAM-202"),
        ("jhr-db-p1", "NAM-202"),
        ("jhr-xx-p1-k7m2x9qa", "NAM-202"),
        ("jhr-db-q1-k7m2x9qa", "NAM-209"),
        ("jhr-db-p0-k7m2x9qa", "NAM-209"),
        ("jhr-db-p-k7m2x9qa", "NAM-209"),
        ("jhr-db-p1-k7m2x9q", "NAM-202"),
        ("jhr-db-p1-k7m2x9qi", "NAM-202"),
        ("jhr-db-p1-K7M2X9QA", "NAM-202"),
        ("jhr-db-p1-bear-down", "NAM-202"),
    ] {
        assert_eq!(ids::parse(bad).unwrap_err().rule, rule, "{bad}");
    }
}

#[test]
fn lifecycle_codes() {
    for ok in ["p1", "p2", "s1", "d1", "l1", "p12"] {
        assert!(ids::is_lifecycle(ok), "{ok}");
    }
    for bad in ["", "p", "p0", "p01", "x1", "P1", "1p"] {
        assert!(!ids::is_lifecycle(bad), "{bad}");
    }
}

#[test]
fn fresh_ids_skip_taken_ones() {
    let mut calls = 0u8;
    let id = ids::fresh("sv", "p1", &|id| id == "jhr-sv-p1-00000000", &mut |bytes| {
        bytes.fill(calls * 33);
        calls += 1;
        Ok(())
    })
    .unwrap();
    assert_eq!(id.to_string(), "jhr-sv-p1-11111111");
    assert!(ids::parse(&id.to_string()).is_ok());
    assert!(ids::fresh("zz", "p1", &|_| false, &mut |_| Ok(())).is_err());
    assert!(ids::fresh("db", "x1", &|_| false, &mut |_| Ok(())).is_err());
}

#[test]
fn encoding_stays_in_the_alphabet() {
    let id = ids::encode([0, 31, 32, 255, 8, 18, 21, 27]);
    assert_eq!(id, "0z0z8jnv");
    assert!(id.bytes().all(|b| ids::ALPHABET.contains(&b)));
}

#[test]
fn scans_a_wrangler_toml() {
    let text = r#"
name = "jhr-sv-p1-aaaaaaaa"

[[d1_databases]]
binding = "DB"
database_name = "jhr-db-p1-bbbbbbbb"

[[r2_buckets]]
binding = "FILES"
bucket_name = "jhr-os-p1-cccccccc"

[[queues.producers]]
binding = "Q"
queue = "jhr-qu-p1-dddddddd"

[[queues.consumers]]
queue = "jhr-qu-p1-dddddddd"
dead_letter_queue = "jhr-qu-p1-eeeeeeee"

[[durable_objects.bindings]]
name = "SCOREBOARD"

[[containers]]
name = "jhr-cp-p1-gggggggg"
class_name = "Oddsmaker"

[env.staging]
name = "jhr-sv-s1-ffffffff"
"#;
    let names = fixed_names("w/wrangler.toml", text).unwrap();
    let got: Vec<(Resource, &str)> = names
        .iter()
        .map(|n| (n.resource, n.name.as_str()))
        .collect();
    assert_eq!(
        got,
        vec![
            (Resource::Worker, "jhr-sv-p1-aaaaaaaa"),
            (Resource::Worker, "jhr-sv-s1-ffffffff"),
            (Resource::D1, "jhr-db-p1-bbbbbbbb"),
            (Resource::R2, "jhr-os-p1-cccccccc"),
            (Resource::Queue, "jhr-qu-p1-dddddddd"),
            (Resource::Queue, "jhr-qu-p1-eeeeeeee"),
            (Resource::Container, "jhr-cp-p1-gggggggg"),
        ]
    );
}

#[test]
fn a_pages_project_is_told_apart() {
    let names = fixed_names(
        "site/wrangler.toml",
        "name = \"jimhillr-site\"\npages_build_output_dir = \"dist\"\n",
    )
    .unwrap();
    assert_eq!(names[0].resource, Resource::Pages);
    assert_eq!(names[0].resource.id_type(), "sv");
}

#[test]
fn baseline_names_and_recorded_ids_pass() {
    let names = vec![
        name("a/wrangler.toml", Resource::Worker, "jimhillr-a"),
        name("a/wrangler.toml", Resource::D1, ID),
    ];
    let baseline = vec![name("a/wrangler.toml", Resource::Worker, "jimhillr-a")];
    let records = vec![record(
        &format!("a/docs/resources/{ID}.toml"),
        &db_record(ID),
    )];
    let report = compare(&names, &baseline, &records);
    assert!(report.ok(), "{}", render(&report));
    assert_eq!((report.ids, report.baselined), (1, 1));
    assert!(render(&report).contains("1 resource IDs; 1 fixed names left"));
}

#[test]
fn a_new_fixed_name_fails() {
    let names = vec![name("a/wrangler.toml", Resource::Pages, "jimhillr-new")];
    let report = compare(&names, &[], &[]);
    assert_eq!(rules(&report), vec!["NAM-202"]);
    assert!(render(&report).contains("--type sv --lifecycle p1"));
}

#[test]
fn an_id_without_a_record_fails() {
    let names = vec![name("a/wrangler.toml", Resource::D1, ID)];
    assert_eq!(rules(&compare(&names, &[], &[])), vec!["NAM-203"]);
}

#[test]
fn an_id_of_the_wrong_type_fails() {
    let id = "jhr-os-p1-k7m2x9qa";
    let names = vec![name("a/wrangler.toml", Resource::D1, id)];
    let body = db_record(id).replace("\"db\"", "\"os\"");
    let records = vec![record(&format!("a/docs/resources/{id}.toml"), &body)];
    assert_eq!(rules(&compare(&names, &[], &records)), vec!["NAM-202"]);
}

#[test]
fn a_stale_baseline_entry_fails() {
    let baseline = vec![name("a/wrangler.toml", Resource::D1, "jimhillr-a")];
    let report = compare(&[], &baseline, &[]);
    assert_eq!(rules(&report), vec!["NAM-207"]);
    assert!(render(&report).contains("only shrinks"));
}

#[test]
fn record_problems_fail() {
    let names = vec![name("a/wrangler.toml", Resource::D1, ID)];
    let path = format!("a/docs/resources/{ID}.toml");
    let check = |records: Vec<RecordFile>| rules(&compare(&names, &[], &records));

    // An unused record, and two records with one ID.
    let unused = "jhr-db-p1-zzzzzzzz";
    assert_eq!(
        check(vec![
            record(&path, &db_record(ID)),
            record(
                &format!("a/docs/resources/{unused}.toml"),
                &db_record(unused)
            ),
        ]),
        vec!["NAM-203"]
    );
    assert_eq!(
        check(vec![
            record(&path, &db_record(ID)),
            record(&format!("b/docs/resources/{ID}.toml"), &db_record(ID)),
        ]),
        vec!["NAM-203"]
    );
    // Misnamed file, no purpose, unparsable.
    assert_eq!(
        check(vec![record("a/docs/resources/x.toml", &db_record(ID))]),
        vec!["NAM-203"]
    );
    assert_eq!(
        check(vec![record(&path, &db_record(ID).replace("picks", " "))]),
        vec!["NAM-203"]
    );
    assert_eq!(
        check(vec![record(&path, "id = 1\n")]),
        vec!["NAM-203", "NAM-203"]
    );
    // Type or lifecycle that differ from the ID.
    assert_eq!(
        check(vec![record(
            &path,
            &db_record(ID).replace("\"p1\"", "\"s1\"")
        )]),
        vec!["NAM-209"]
    );
    assert_eq!(
        check(vec![record(
            &path,
            &db_record(ID).replace("\"db\"", "\"kv\"")
        )]),
        vec!["NAM-209"]
    );
}

#[test]
fn two_files_claiming_one_worker_fail() {
    // What main holds after two branches each added the same new Worker.
    let id = "jhr-sv-p1-k7m2x9qa";
    let records = vec![
        record(
            &format!("a/docs/resources/{id}.toml"),
            &db_record(id).replace("\"db\"", "\"sv\""),
        ),
        record(&format!("a/docs/resources/{ID}.toml"), &db_record(ID)),
    ];
    let one = vec![
        name("a/wrangler.toml", Resource::Worker, id),
        name("a/wrangler.toml", Resource::D1, ID),
        // Another Worker may bind the same database.
        name("b/wrangler.toml", Resource::D1, ID),
    ];
    let report = compare(&one, &[], &records);
    assert!(report.ok(), "{}", render(&report));

    let mut two = one;
    two.push(name("b/wrangler.toml", Resource::Worker, id));
    let report = compare(&two, &[], &records);
    assert_eq!(rules(&report), vec!["NAM-203"]);
    assert!(
        report.findings[0]
            .message
            .contains("b/wrangler.toml and a/wrangler.toml both claim Worker")
    );
}

#[test]
fn record_paths() {
    assert!(records::is_record_path(
        "bear_down/docs/resources/jhr-db-p1-k7m2x9qa.toml"
    ));
    assert!(!records::is_record_path(
        "bear_down/docs/resources/README.md"
    ));
    assert!(!records::is_record_path("bear_down/docs/cost.toml"));
}

#[test]
fn checks_a_repo() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let git = |args: &[&str]| {
        assert!(
            Command::new("git")
                .arg("-C")
                .arg(root)
                .args(args)
                .env_remove("GIT_DIR")
                .env_remove("GIT_INDEX_FILE")
                .env_remove("GIT_WORK_TREE")
                .status()
                .unwrap()
                .success()
        );
    };
    git(&["init", "-q"]);
    let write = |path: &str, text: &str| {
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    };
    write(
        "a/wrangler.toml",
        &format!("name = \"jimhillr-a\"\n[[d1_databases]]\ndatabase_name = \"{ID}\"\n"),
    );
    write(&format!("a/docs/resources/{ID}.toml"), &db_record(ID));
    write(
        BASELINE,
        "[[names]]\nfile = \"a/wrangler.toml\"\nresource = \"worker\"\nname = \"jimhillr-a\"\n",
    );
    git(&["add", "."]);
    let report = check(root).unwrap();
    assert!(report.ok(), "{}", render(&report));
    assert_eq!(report.ids, 1);

    write("b/wrangler.toml", "name = \"jimhillr-b\"\n");
    git(&["add", "."]);
    assert_eq!(rules(&check(root).unwrap()), vec!["NAM-202"]);
}
