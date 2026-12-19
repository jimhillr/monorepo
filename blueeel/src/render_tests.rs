//! Render the page with dioxus-ssr and check what a visitor sees, not the
//! source text.

use super::{App, LessonCard, LessonCardProps};
use dioxus::prelude::*;

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn page() -> String {
    render(App)
}

#[test]
fn shows_the_brand_and_promise() {
    let html = page();
    assert!(html.contains(">Blue Eel</h1>"), "{html}");
    assert!(html.contains("Everyone deserves to read"));
    assert!(html.contains("...we help get them there."));
}

#[test]
fn nav_links_reach_sections_on_the_page() {
    let html = page();
    for (target, words) in [("about", "About"), ("lessons", "Lessons")] {
        assert!(
            html.contains(&format!("href=\"#{target}\""))
                && html.contains(&format!(">{words}</a>")),
            "nav link to #{target}"
        );
        assert!(
            html.contains(&format!("id=\"{target}\"")),
            "section #{target}"
        );
    }
}

#[test]
fn about_section_says_what_we_do() {
    let html = page();
    assert!(html.contains("What We Do"));
    assert!(html.contains("We are building reading instruction"));
    assert!(html.contains("the areas they will cover"));
}

#[test]
fn lists_the_four_approaches() {
    let html = page();
    assert!(html.contains("Our Approach"));
    for title in [
        "Phonological Awareness",
        "Reading Comprehension",
        "Fluency Building",
        "Vocabulary Development",
    ] {
        assert!(html.contains(&format!(">{title}</h3>")), "{title}");
    }
    assert!(html.contains("The lessons will cover these four areas."));
}

#[test]
fn footer_links_open_outside_resources_in_a_new_tab() {
    let html = page();
    for (href, words) in [
        ("https://dyslexiaida.org", "Dyslexia Resources"),
        ("https://CHADD.org", "CHADD.org"),
    ] {
        let link = format!("href=\"{href}\" target=\"_blank\"");
        assert!(html.contains(&link), "{link} in {html}");
        assert!(html.contains(&format!(">{words}</a>")), "{words}");
    }
    assert!(html.contains("Lessons are coming soon."));
}

#[test]
fn lesson_card_shows_its_title_and_description() {
    fn card() -> Element {
        rsx! { LessonCard { title: "Sight Words", description: "Read common words at a glance." } }
    }
    let html = render(card);
    assert!(html.contains(">Sight Words</h3>"), "{html}");
    assert!(html.contains(">Read common words at a glance.</p>"));
    let _ = LessonCardProps {
        title: String::new(),
        description: String::new(),
    };
}

#[test]
fn claims_nothing_the_page_does_not_ship() {
    let html = page();
    for claim in [
        "offers",
        "personalized learning paths",
        "interactive lessons",
        "All Rights Reserved",
        "Blue Eel Education",
    ] {
        assert!(!html.contains(claim), "page claims {claim:?}");
    }
}
