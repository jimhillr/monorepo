//! The home page: today's dinner and this week's plan, then the intro and
//! the book.

use chrono::{Local, NaiveDate};
use dioxus::prelude::*;

use crate::components::MarkdownBlocks;
use crate::route::Route;
use crate::schedule::{dinner_on, iso_week};

pub const INTRO_MD: &str = include_str!("../../../content/intro.md");

#[component]
pub fn Home() -> Element {
    rsx! {
        HomeOn { today: Local::now().date_naive() }
    }
}

/// The home page as it reads on `today`.
#[component]
fn HomeOn(today: NaiveDate) -> Element {
    let dinner = dinner_on(today);
    let week = iso_week(today);

    rsx! {
        div {
            class: "home-container",
            h1 { "The Engineer's 365 Cookbook" }

            // What most visits are for, before the introduction (COOK-006).
            div {
                class: "navigation-cards",

                if let Some(dinner) = dinner {
                    div {
                        class: "navigation-card recipe-card",
                        h2 { "Today's dinner" }
                        p {
                            class: "card-dish",
                            strong { "{dinner.title}" }
                            if dinner.placeholder {
                                " (not a real recipe yet)"
                            }
                        }
                        p {
                            time { datetime: "{today}", {today.format("%A %-d %B").to_string()} }
                        }
                        Link { to: Route::Recipe { day: dinner.day }, "See today's recipe" }
                    }
                }

                div {
                    class: "navigation-card plan-card",
                    h2 { "This week's plan" }
                    p { class: "card-dish", strong { "Week {week}" } }
                    p { "Seven dinners and one shopping list." }
                    Link { to: Route::Plan { week }, "See this week's plan" }
                }
            }

            div {
                class: "intro-description",
                MarkdownBlocks { markdown: INTRO_MD }
            }

            div {
                class: "navigation-cards",
                div {
                    class: "navigation-card book-card",
                    span { class: "card-icon", "📖" }
                    h2 { "The Book" }
                    p { "Page through the cookbook as it will print: one recipe a page, with an introduction and an index." }
                    Link { to: Route::BookStart {}, "Preview the book" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_page;
    use cookbook_core::markdown::{self, Block, Inline};

    #[test]
    fn todays_dinner_by_name_and_the_plan_come_before_the_introduction() {
        let page = test_page::render(|| {
            let today = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
            rsx! { HomeOn { today } }
        });
        let at = |text: &str| page.find(text).unwrap_or_else(|| panic!("{text}: {page}"));
        let dish = dinner_on(NaiveDate::from_ymd_opt(2026, 12, 7).unwrap()).unwrap();
        assert!(at(&dish.title) < at("intro-description"));
        assert!(at(&format!("href=\"/recipe/{}\"", dish.day)) < at("intro-description"));
        assert!(at("href=\"/plan/50\"") < at("intro-description"));
        assert!(page.contains("Monday 7 December"), "{page}");
    }

    #[test]
    fn test_intro_md_content_loaded() {
        // Test that intro.md content is loaded and not empty
        assert!(!INTRO_MD.is_empty(), "INTRO_MD should not be empty");
        assert!(
            INTRO_MD.contains("Engineer's 365 Cookbook"),
            "INTRO_MD should contain the cookbook title"
        );
    }

    #[test]
    fn test_intro_md_renders_as_paragraphs_with_emphasized_title() {
        let blocks = markdown::parse(INTRO_MD);
        assert_eq!(blocks.len(), 3, "intro should have three paragraphs");
        let Some(Block::Paragraph(first)) = blocks.first() else {
            panic!("intro should start with a paragraph");
        };
        assert_eq!(
            first.first(),
            Some(&Inline::Emphasis("The Engineer's 365 Cookbook".to_string()))
        );
        for block in &blocks {
            let Block::Paragraph(spans) = block else {
                panic!("intro should only have paragraphs");
            };
            for span in spans {
                if let Inline::Text(text) = span {
                    assert!(!text.contains('*'), "literal Markdown marker in {text:?}");
                    assert!(!text.contains('\n'), "unjoined line break in {text:?}");
                }
            }
        }
    }

    #[test]
    fn test_intro_md_content_quality() {
        // Test that intro.md has expected content
        assert!(
            INTRO_MD.contains("Jim R. Hill"),
            "INTRO_MD should contain the author name"
        );
        assert!(
            INTRO_MD.contains("year"),
            "INTRO_MD should mention the year"
        );
        assert!(
            INTRO_MD.len() > 100,
            "INTRO_MD should have substantial content"
        );
    }
}
