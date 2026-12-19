use dioxus::prelude::*;

#[cfg(test)]
mod render_tests;

/// The deep blue of the header, footer and headings.
const NAVY: &str = "#0c4a6e";

/// The approaches the Lessons section lists, as (title, description).
const LESSONS: [(&str, &str); 4] = [
    (
        "Phonological Awareness",
        "Build foundational skills in recognizing and manipulating sounds in words.",
    ),
    (
        "Reading Comprehension",
        "Develop strategies for understanding and analyzing written text.",
    ),
    (
        "Fluency Building",
        "Practice reading smoothly and confidently with appropriate expression.",
    ),
    (
        "Vocabulary Development",
        "Expand word knowledge and understanding.",
    ),
];

/// Outside resources the footer links to, as (address, words).
const RESOURCES: [(&str, &str); 2] = [
    ("https://dyslexiaida.org", "Dyslexia Resources"),
    ("https://CHADD.org", "CHADD.org"),
];

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        div {
            class: "container",
            style: "font-family: system-ui, -apple-system, sans-serif; max-width: 1200px; margin: 0 auto; padding: 20px;",
            Header {}
            Hero {}
            About {}
            Lessons {}
            Footer {}
        }
    }
}

#[component]
fn Header() -> Element {
    rsx! {
        header {
            style: "background-color: {NAVY}; color: white; padding: 20px; border-radius: 8px; margin-bottom: 30px;",
            nav {
                style: "display: flex; justify-content: space-between; align-items: center;",
                h1 { style: "font-size: 2rem; margin: 0;", "Blue Eel" }
                Nav {}
            }
        }
    }
}

/// The header's links to the sections below.
#[component]
fn Nav() -> Element {
    rsx! {
        div {
            style: "display: flex; gap: 20px;",
            NavLink { target: "about", words: "About" }
            NavLink { target: "lessons", words: "Lessons" }
        }
    }
}

/// A pill-shaped header link to a section further down the page.
#[component]
fn NavLink(target: &'static str, words: &'static str) -> Element {
    rsx! {
        a {
            style: "color: white; text-decoration: none; padding: 8px 16px; border: 2px solid white; border-radius: 20px; transition: background-color 0.3s;",
            href: "#{target}",
            "{words}"
        }
    }
}

#[component]
fn Hero() -> Element {
    rsx! {
        section {
            style: "text-align: center; padding: 60px 20px; background: linear-gradient(135deg, {NAVY} 0%, #0e7490 100%); color: white; border-radius: 8px; margin-bottom: 30px;",
            h2 {
                style: "font-size: 3rem; margin-bottom: 20px; font-weight: 600;",
                "Everyone deserves to read"
            }
            p { style: "font-size: 1.5rem; margin: 0;", "...we help get them there." }
        }
    }
}

/// A titled section that the header's links can jump to by its id.
#[component]
fn Section(
    id: &'static str,
    heading: &'static str,
    background: &'static str,
    children: Element,
) -> Element {
    rsx! {
        section {
            id,
            style: "padding: 40px; background-color: {background}; border-radius: 8px; margin-bottom: 30px;",
            h2 {
                style: "color: {NAVY}; font-size: 2.5rem; margin-bottom: 20px;",
                "{heading}"
            }
            {children}
        }
    }
}

#[component]
fn About() -> Element {
    rsx! {
        Section {
            id: "about",
            heading: "What We Do",
            background: "#f0f9ff",
            p {
                style: "font-size: 1.1rem; line-height: 1.6; color: #334155;",
                "We are building reading instruction and support for learners of all ages, including
                people working with dyslexia or other reading challenges. The lessons aren't ready
                yet: this page shows the areas they will cover. Until then, the links at the bottom
                of the page point to groups that can help today."
            }
        }
    }
}

#[component]
fn Lessons() -> Element {
    rsx! {
        Section {
            id: "lessons",
            heading: "Our Approach",
            background: "transparent",
            p {
                style: "font-size: 1.1rem; line-height: 1.6; color: #334155;",
                "The lessons will cover these four areas. They aren't built yet, so the cards don't open anything."
            }
            div {
                style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(250px, 1fr)); gap: 20px;",
                for (title, description) in LESSONS {
                    LessonCard { title, description }
                }
            }
        }
    }
}

#[component]
fn LessonCard(title: String, description: String) -> Element {
    rsx! {
        div {
            style: "background-color: white; padding: 30px; border-radius: 8px; box-shadow: 0 2px 8px rgba(0,0,0,0.1); transition: transform 0.3s;",
            h3 {
                style: "color: {NAVY}; font-size: 1.5rem; margin-bottom: 15px;",
                "{title}"
            }
            p { style: "color: #64748b; line-height: 1.5;", "{description}" }
        }
    }
}

#[component]
fn Footer() -> Element {
    rsx! {
        footer {
            style: "background-color: {NAVY}; color: white; padding: 30px; border-radius: 8px; text-align: center; margin-top: 40px;",
            Resources {}
            Status {}
        }
    }
}

/// The footer's row of links to outside resources.
#[component]
fn Resources() -> Element {
    rsx! {
        div {
            style: "margin-bottom: 20px;",
            for (href, words) in RESOURCES {
                OutsideLink { href, words }
            }
        }
    }
}

/// A link to another site, opened in a new tab so the page stays open.
#[component]
fn OutsideLink(href: &'static str, words: &'static str) -> Element {
    rsx! {
        a {
            style: "color: white; text-decoration: none; margin: 0 15px;",
            href,
            target: "_blank",
            "{words}"
        }
    }
}

/// The footer's note on where Blue Eel stands, in place of a copyright line
/// no company or year backs yet.
#[component]
fn Status() -> Element {
    rsx! {
        p {
            style: "margin: 10px 0 0 0; font-size: 0.9rem;",
            "Blue Eel is in early development. Lessons are coming soon."
        }
    }
}
