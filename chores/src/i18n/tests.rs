use std::fs;
use std::path::Path;

use super::check::check;
use super::load::{Loaded, load};
use super::review::{Status, front_matter};
use super::{Finding, fluent, layout, plurals, pseudo, ratchet, status, strings};

/// Writes `files` under a temp root and loads the one project they make.
fn project(files: &[(&str, &str)]) -> (tempfile::TempDir, Loaded) {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let full = dir.path().join(path);
        fs::create_dir_all(full.parent().unwrap()).unwrap();
        fs::write(full, text).unwrap();
    }
    let loaded = reload(dir.path(), files);
    (dir, loaded)
}

fn reload(root: &Path, files: &[(&str, &str)]) -> Loaded {
    let paths: Vec<String> = files.iter().map(|(p, _)| (*p).to_string()).collect();
    let projects = layout::scan(&paths);
    assert_eq!(projects.len(), 1, "one project: {projects:?}");
    load(root, projects.values().next().unwrap()).unwrap()
}

fn codes(findings: &[Finding]) -> Vec<&str> {
    findings.iter().map(|f| f.code.as_str()).collect()
}

fn hash_of(ftl: &str, id: &str) -> String {
    let resource = fluent::parse(ftl).unwrap();
    fluent::messages(&resource)[id].hash.clone()
}

const EN: &str = "app/web/locales/en-US/main.ftl";
const ES: &str = "app/web/locales/es/main.ftl";
const ES_REVIEW: &str = "app/web/locales/es/main.review.toml";
const EN_TEXT: &str = "hello = Hello, { $name }!\ngames =\n    { $count ->\n        [one] One game\n       *[other] { $count } games\n    }\n";

#[test]
fn a_clean_project_has_no_findings() {
    let es = "hello = ¡Hola, { $name }!\ngames =\n    { $count ->\n        [one] Un partido\n       *[other] { $count } partidos\n    }\n";
    let (_dir, loaded) = project(&[(EN, EN_TEXT), (ES, es)]);
    assert_eq!(check(&loaded), Vec::<Finding>::new());
}

#[test]
fn a_file_that_does_not_parse_is_i18n_001() {
    let (_dir, loaded) = project(&[(EN, "hello = { $name\n")]);
    assert_eq!(codes(&check(&loaded)), ["I18N-001"]);
}

#[test]
fn a_variable_en_us_lacks_is_i18n_002() {
    let (_dir, loaded) = project(&[(EN, "hello = Hello\n"), (ES, "hello = Hola { $nombre }\n")]);
    let findings = check(&loaded);
    assert_eq!(codes(&findings), ["I18N-002"]);
    assert!(findings[0].message.contains("$nombre"), "{findings:?}");
}

#[test]
fn a_missing_plural_category_is_i18n_003() {
    let pl = "app/web/locales/pl/main.ftl";
    let short = "games =\n    { $count ->\n        [one] Jeden mecz\n       *[other] { $count } meczów\n    }\n";
    let (_dir, loaded) = project(&[
        (EN, "games = { $count ->\n  [one] One\n *[other] Many\n}\n"),
        (pl, short),
    ]);
    let findings = check(&loaded);
    assert_eq!(codes(&findings), ["I18N-003"]);
    assert!(
        findings[0].message.contains("[few], [many]"),
        "{findings:?}"
    );

    let full = "games =\n    { $count ->\n        [one] Jeden mecz\n        [few] { $count } mecze\n        [many] { $count } meczów\n       *[other] { $count } meczu\n    }\n";
    let (_dir, loaded) = project(&[
        (EN, "games = { $count ->\n  [one] One\n *[other] Many\n}\n"),
        (pl, full),
    ]);
    assert_eq!(check(&loaded), Vec::<Finding>::new());
}

#[test]
fn en_us_itself_needs_one_and_other() {
    let (_dir, loaded) = project(&[(EN, "games = { $count ->\n  [few] Few\n *[other] Many\n}\n")]);
    assert_eq!(codes(&check(&loaded)), ["I18N-003"]);
}

#[test]
fn a_shipped_locale_must_review_what_may_not_fall_back() {
    let config = (
        "app/docs/i18n.toml",
        "shipped = [\"es\"]\nno_fallback = [\"main.ftl#hello\"]\n",
    );
    let es = "hello = ¡Hola, { $name }!\n";
    let (_dir, loaded) = project(&[(EN, EN_TEXT), (ES, es), config]);
    let findings = check(&loaded);
    assert_eq!(
        codes(&findings),
        ["I18N-004"],
        "games may fall back, hello may not"
    );

    let reviewed = format!(
        "[hello]\nsource = \"{}\"\nstate = \"reviewed\"\nreviewer = \"ana\"\ndate = 2026-12-22\n",
        hash_of(EN_TEXT, "hello")
    );
    let files = [
        (EN, EN_TEXT),
        (ES, es),
        config,
        (ES_REVIEW, reviewed.as_str()),
    ];
    let (_dir, loaded) = project(&files);
    assert_eq!(check(&loaded), Vec::<Finding>::new());

    // Editing the en-US text makes the review stale.
    let edited = EN_TEXT.replace("Hello,", "Hi,");
    let files = [
        (EN, edited.as_str()),
        (ES, es),
        config,
        (ES_REVIEW, reviewed.as_str()),
    ];
    let (_dir, loaded) = project(&files);
    let findings = check(&loaded);
    assert_eq!(codes(&findings), ["I18N-004"]);
    assert!(findings[0].message.contains("stale"), "{findings:?}");
}

#[test]
fn reviews_and_pages_of_nothing_are_i18n_005() {
    let review = "[gone]\nsource = \"0\"\nstate = \"draft\"\n";
    let page = (
        "app/docs/user/es/gone.md",
        "---\nsource: abc\nstate: draft\n---\n# Hola\n",
    );
    let (_dir, loaded) = project(&[(EN, EN_TEXT), (ES_REVIEW, review), page]);
    assert_eq!(codes(&check(&loaded)), ["I18N-005", "I18N-005"]);
}

#[test]
fn bad_settings_are_i18n_006() {
    let (_dir, loaded) = project(&[(EN, EN_TEXT), ("app/docs/i18n.toml", "ship = []\n")]);
    assert_eq!(codes(&check(&loaded)), ["I18N-006"]);
    let (_dir, loaded) = project(&[
        (EN, EN_TEXT),
        ("app/docs/i18n.toml", "shipped = [\"en-XA\", \"en-US\"]\n"),
    ]);
    assert_eq!(codes(&check(&loaded)), ["I18N-006", "I18N-006"]);
    let (_dir, loaded) = project(&[(EN, EN_TEXT), (ES_REVIEW, "[hello]\nstate = \"done\"\n")]);
    assert_eq!(codes(&check(&loaded)), ["I18N-006"]);
}

#[test]
fn a_locale_folder_cldr_does_not_know_is_i18n_007() {
    let (_dir, loaded) = project(&[
        (EN, EN_TEXT),
        ("app/web/locales/spanish/main.ftl", "hello = Hola\n"),
    ]);
    assert_eq!(codes(&check(&loaded)), ["I18N-007"]);
}

#[test]
fn a_leftover_translation_is_a_warning() {
    let (_dir, loaded) = project(&[(EN, EN_TEXT), (ES, "old = Viejo\n")]);
    let findings = check(&loaded);
    assert_eq!(codes(&findings), ["I18N-008"]);
    assert!(!findings[0].error);
}

#[test]
fn status_counts_each_state() {
    let es = "hello = ¡Hola, { $name }!\n";
    let review = format!(
        "[hello]\nsource = \"{}\"\nstate = \"reviewed\"\n",
        hash_of(EN_TEXT, "hello")
    );
    let english = ("app/docs/user/README.md", "# Guide\n");
    let spanish = (
        "app/docs/user/es/README.md",
        "---\nsource: old\nstate: reviewed\n---\n# Guía\n",
    );
    let files = [
        (EN, EN_TEXT),
        (ES, es),
        (ES_REVIEW, review.as_str()),
        english,
        spanish,
    ];
    let (_dir, loaded) = project(&files);
    let rows = status::rows(&[loaded]);
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    assert_eq!((row.locale.as_str(), row.shipped), ("es", false));
    assert_eq!(row.counts.get(&Status::Reviewed), Some(&1));
    assert_eq!(row.counts.get(&Status::Missing), Some(&1), "games");
    assert_eq!(row.counts.get(&Status::Stale), Some(&1), "the page");
    assert!(status::table(&rows).contains("app\tes\tno\t1\t0\t1\t1"));
}

#[test]
fn pseudo_locales_keep_ids_and_variables() {
    let resource = fluent::parse(EN_TEXT).unwrap();
    let source = fluent::messages(&resource);
    for (kind, _) in pseudo::Kind::ALL {
        let out = pseudo::transform(&resource, kind);
        let parsed = fluent::parse(&out).unwrap_or_else(|e| panic!("{out}\n{e:?}"));
        let messages = fluent::messages(&parsed);
        assert_eq!(
            messages.keys().collect::<Vec<_>>(),
            source.keys().collect::<Vec<_>>()
        );
        for (id, m) in &messages {
            assert_eq!(m.vars, source[id].vars, "{out}");
            assert_eq!(m.plurals, source[id].plurals, "{out}");
        }
    }
    let long = pseudo::transform(&resource, pseudo::Kind::Long);
    assert!(long.contains("⟦Ĥéļļö, "), "{long}");
    assert!(
        long.contains("[one] ⟦") || long.contains("Öñé ĝåɱé"),
        "{long}"
    );
    let mirrored = pseudo::transform(&resource, pseudo::Kind::Mirrored);
    assert!(mirrored.contains("\u{202E}Hello,\u{202C}"), "{mirrored}");
}

#[test]
fn plural_categories_come_from_cldr() {
    let names = |l| plurals::needed(l).unwrap().into_iter().collect::<Vec<_>>();
    assert_eq!(names("en-US"), ["one", "other"]);
    assert_eq!(names("pl"), ["few", "many", "one", "other"]);
    assert_eq!(names("es-MX"), names("es"));
    assert!(plurals::is_locale("pt-BR"));
    assert!(!plurals::is_locale("spanish"));
    assert!(!plurals::is_locale("faq"));
}

#[test]
fn front_matter_reads_the_review() {
    let review = front_matter(
        "---\nsource: abc\nstate: reviewed\nreviewer: ana\ndate: 2026-12-22\n---\n# Hi\n",
    )
    .unwrap()
    .unwrap();
    assert_eq!(review.source, "abc");
    assert_eq!(front_matter("# No front matter\n").unwrap(), None);
    assert!(front_matter("---\nsource: abc\nstate: maybe\n---\n").is_err());
}

#[test]
fn rsx_text_and_read_attributes_count() {
    let code = r#"
        fn view() -> Element {
            let label = "not in rsx";
            rsx! {
                div { class: "card", title: "Your picks",
                    h2 { "Schedule" }
                    p { "{count} games" }
                    span { "{count}" }
                    button { onclick: move |_| save("Saved"), aria_label: "Save", "Save it" }
                    // "a comment"
                    img { src: "/a.png", alt: "Bear" }
                }
            }
        }
    "#;
    // title, Schedule, "{count} games", aria_label, "Save it", alt.
    assert_eq!(strings::count_rsx(code), 6);
}

#[test]
fn html_text_and_read_attributes_count() {
    let html = r#"<!doctype html><html><head><title>Bear Down</title>
        <meta name="description" content="NFL picks">
        <meta name="viewport" content="width=device-width">
        <style>body { color: red }</style><script>let a = "x";</script></head>
        <body><!-- note --><img alt="Logo" src="a.png"><p>&nbsp;</p><p>Loading…</p></body></html>"#;
    // title text, description content, alt, Loading.
    assert_eq!(strings::count_html(html), 4);
}

#[test]
fn only_source_files_count() {
    assert!(strings::counts_file("app/web/src/main.rs"));
    assert!(strings::counts_file("app/web/index.html"));
    assert!(!strings::counts_file("app/web/src/tests.rs"));
    assert!(!strings::counts_file("app/web/tests/e2e.rs"));
    assert!(!strings::counts_file("app/web/dist/index.html"));
    assert!(!strings::counts_file("app/web/README.md"));
}

#[test]
fn the_baseline_only_goes_down() {
    let path = "app/docs/i18n.toml";
    assert_eq!(ratchet::compare(path, 5, Some(5), true), None);
    assert_eq!(
        ratchet::compare(path, 6, Some(5), true).unwrap().code,
        "I18N-010"
    );
    let lower = ratchet::compare(path, 4, Some(5), true).unwrap();
    assert_eq!((lower.code.as_str(), lower.error), ("I18N-011", false));
    assert!(ratchet::compare(path, 4, None, true).unwrap().error);
    assert!(!ratchet::compare(path, 4, None, false).unwrap().error);

    let text = "shipped = []\nstrings = 9\n";
    assert_eq!(
        ratchet::with_baseline(Some(text), 7),
        "shipped = []\nstrings = 7\n"
    );
    let new = ratchet::with_baseline(None, 3);
    assert!(new.ends_with("strings = 3\n"), "{new}");
    assert!(
        toml::from_str::<super::review::Config>(&new).is_ok(),
        "{new}"
    );
}
