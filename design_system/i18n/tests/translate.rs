//! The library as an app uses it: a translation over en-US, and a page that
//! changes locale.

use design_system_i18n::{Catalog, I18n, Label, LoadError, Locale, Message, msg, tr_in};

fn locale(tag: &str) -> Locale {
    tag.parse().unwrap()
}

fn load(tag: &str, files: &[(&str, &str)]) -> Result<I18n, LoadError> {
    let files: Vec<_> = files.iter().map(|(of, text)| (locale(of), *text)).collect();
    I18n::load(locale(tag), &files)
}

#[test]
fn a_message_comes_from_the_nearest_locale_that_has_it() {
    let i18n = load(
        "es-MX",
        &[
            (
                "es",
                "ds-footer-help = Ayuda\nds-footer-about = Acerca de\n",
            ),
            ("es-MX", "ds-footer-help = Ayudar\n"),
        ],
    )
    .unwrap();
    assert_eq!(tr_in!(i18n, msg::DS_FOOTER_HELP), "Ayudar");
    assert_eq!(tr_in!(i18n, msg::DS_FOOTER_ABOUT), "Acerca de");
    assert_eq!(tr_in!(i18n, msg::DS_FOOTER_PRIVACY), "Privacy");
    assert_eq!(i18n.locale().to_string(), "es-MX");
}

#[test]
fn a_translation_that_needs_more_than_it_gets_shows_in_en_us() {
    let i18n = load("es", &[("es", "ds-footer-by = { $app } de { $nobody }\n")]).unwrap();
    assert_eq!(
        tr_in!(i18n, msg::DS_FOOTER_BY, app = "Bear Down"),
        "Bear Down by jimhillr"
    );
}

#[test]
fn plurals_follow_the_translation_language() {
    let games = "ds-footer-by = { $app ->
    [one] { $app } mecz
    [few] { $app } mecze
    [many] { $app } meczów
   *[other] { $app } meczu
}
";
    let i18n = load("pl", &[("pl", games)]).unwrap();
    let say = |n: i32| tr_in!(i18n, msg::DS_FOOTER_BY, app = n);
    assert_eq!([say(1), say(3), say(5)], ["1 mecz", "3 mecze", "5 meczów"]);
}

#[test]
fn only_right_to_left_text_gets_isolation_marks() {
    let i18n = load("ar", &[("ar", "ds-footer-by = { $app } من jimhillr\n")]).unwrap();
    let by = tr_in!(i18n, msg::DS_FOOTER_BY, app = "Bear Down");
    assert!(by.starts_with("\u{2068}Bear Down\u{2069} "), "{by:?}");
    assert_eq!(i18n.direction().as_str(), "rtl");
}

#[test]
fn a_message_written_out_as_rust_reads_as_fluent_writes_it() {
    let files = [
        include_str!("../locales/en-US/consent.ftl"),
        include_str!("../locales/en-US/footer.ftl"),
    ];
    let fluent = load("en", &files.map(|text| ("en", text))).unwrap();
    let rust = I18n::en_us();
    for message in [msg::DS_CONSENT_ASK, msg::DS_CONSENT_MORE, msg::DS_FOOTER_BY] {
        let args = [
            ("purpose", "A".into()),
            ("summary", 1.into()),
            ("app", 2.5.into()),
        ];
        assert_eq!(rust.text(message, &args), fluent.text(message, &args));
    }
    assert_eq!(
        tr_in!(rust, msg::DS_CONSENT_ASK, purpose = "Replay", summary = 1),
        "<b>Replay</b>: 1."
    );
}

#[test]
fn a_plural_in_en_us_goes_through_fluent() {
    static FILE: Catalog = Catalog::new(
        "games = { $count ->\n    [one] { $count } game\n   *[other] { $count } games\n }\n",
    );
    const GAMES: Message = Message::fluent("games", &["count"], &FILE);
    let i18n = I18n::en_us();
    let say = |n: usize| tr_in!(i18n, GAMES, count = n);
    assert_eq!([say(1), say(2)], ["1 game", "2 games"]);
}

#[test]
fn files_that_cannot_be_used_are_refused() {
    let error = |files: &[(&str, &str)]| load("es", files).err().unwrap();
    assert_eq!(
        error(&[("fr", "a = b\n")]),
        LoadError::NotInChain(locale("fr"))
    );
    // What a host that answers every path with its home page sends.
    let page = error(&[("es", "<!DOCTYPE html>\n<html></html>\n")]);
    assert!(matches!(page, LoadError::Unreadable(..)), "{page}");
    let twice = error(&[("es", "a = 1\n"), ("es", "a = 2\n")]);
    assert!(
        twice.to_string().starts_with("two es files clash: "),
        "{twice}"
    );
}

#[test]
fn a_label_is_ours_to_translate_or_the_apps_own_words() {
    let i18n = load("es", &[("es", "ds-footer-help = Ayuda\n")]).unwrap();
    assert_eq!(Label::from(msg::DS_FOOTER_HELP).text(&i18n), "Ayuda");
    assert_eq!(Label::from("Help").text(&i18n), "Help");
    assert_eq!(Label::from("Scores".to_string()).text(&i18n), "Scores");
}

#[cfg(feature = "dioxus")]
mod page {
    use super::*;
    use design_system_i18n::{tr, use_i18n_provider};
    use dioxus::prelude::*;

    #[component]
    fn Help() -> Element {
        rsx! { p { {tr!(msg::DS_FOOTER_HELP)} } }
    }

    fn in_es() -> I18n {
        load("es", &[("es", "ds-footer-help = Ayuda\n")]).unwrap()
    }

    #[component]
    fn Arrives() -> Element {
        let mut current = use_i18n_provider(I18n::en_us);
        use_effect(move || current.set(in_es()));
        rsx! { Help {} }
    }

    #[test]
    fn a_page_shows_en_us_until_its_locale_arrives() {
        let mut dom = VirtualDom::new(Arrives);
        dom.rebuild_in_place();
        assert_eq!(dioxus_ssr::render(&dom), "<p>Help</p>");
        // Runs the effect that loads the locale, then what it changed.
        for _ in 0..2 {
            dom.process_events();
            dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
        }
        assert_eq!(dioxus_ssr::render(&dom), "<p>Ayuda</p>");
    }

    #[test]
    fn an_app_without_a_provider_shows_en_us() {
        let mut dom = VirtualDom::new(Help);
        dom.rebuild_in_place();
        assert_eq!(dioxus_ssr::render(&dom), "<p>Help</p>");
    }
}
