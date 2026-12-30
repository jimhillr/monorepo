//! The home page, the privacy page and the missing page.

use dioxus::prelude::*;

use crate::books::Book;
use crate::pack::COVER_SIDE;
use crate::{MAIL, SITE_NAME};

/// The site in one sentence, for search results and link previews.
pub const DESCRIPTION: &str = "Rhyming picture books about tiny tree folk with pretend powers who find real science outdoors. For ages 3 to 5. Read all 20 free, right here.";

#[component]
fn Shelf(books: Vec<Book>) -> Element {
    rsx! {
        ul { class: "shelf",
            for book in books {
                li {
                    a { href: book.path(),
                        img {
                            src: book.cover(),
                            alt: "",
                            width: "{COVER_SIDE}",
                            height: "{COVER_SIDE}",
                            loading: "lazy",
                            decoding: "async",
                        }
                        h3 { "{book.title}" }
                    }
                    p { "{book.entry.blurb}" }
                }
            }
        }
    }
}

/// The books whose pictures are painted: everything after the edition Jim's
/// drawing kit made alone.
fn painted(books: &[Book]) -> Vec<usize> {
    books
        .iter()
        .filter(|b| b.edition != "v3")
        .map(|b| b.entry.n)
        .collect()
}

/// Book numbers in reading order as people say them: `1 to 4 and 9 to 12`.
fn runs(numbers: &[usize]) -> String {
    let runs: Vec<String> = numbers
        .chunk_by(|a, b| a + 1 == *b)
        .filter_map(|run| match run {
            [] => None,
            [only] => Some(only.to_string()),
            [first, .., last] => Some(format!("{first} to {last}")),
        })
        .collect();
    match runs.as_slice() {
        [] => String::new(),
        [only] => only.clone(),
        [before @ .., last] => format!("{} and {last}", before.join(", ")),
    }
}

/// How the books are made, said plainly (`psy_ents` decision 0003).
#[must_use]
pub fn made(books: &[Book]) -> Vec<String> {
    let painted = painted(books);
    let rest = if painted.len() < books.len() {
        format!(
            "Books {} have the new paintings so far. The others still show earlier drawings, and change here as each one is painted.",
            runs(&painted)
        )
    } else {
        "Every book has its new paintings.".to_string()
    };
    vec![
        "Jim Hill plans each book and decides what stays in it: the adventure, the ten science words, and what's hidden on the pages.".to_string(),
        "AI tools help make them. They helped write the verses and draw every scene. The newest pictures are then painted by an image AI, working from those drawings, and checked page by page.".to_string(),
        rest,
        "Older versions stay here too. Pick one under a book's title to see how it changed.".to_string(),
    ]
}

#[component]
pub fn HomePage(books: Vec<Book>) -> Element {
    let Some(first) = books.first().cloned() else {
        return rsx! {};
    };
    let fan: Vec<Book> = books.iter().take(3).cloned().collect();
    let count = books.len();
    rsx! {
        main { id: "main",
            section { class: "hero",
                div { class: "hero-text",
                    h1 { "{SITE_NAME}" }
                    p { class: "lede", "Tiny tree folk with pretend powers, out finding real science. Rhyming picture books for ages 3 to 5 and whoever is reading to them." }
                    p { class: "actions",
                        a { class: "button", href: first.path(), "Read {first.title}" }
                        a { class: "quiet", href: "#books", "See all {count} books" }
                    }
                }
                div { class: "fan", "aria-hidden": "true",
                    // Only the front one shows whole, so the others are small.
                    for (i , book) in fan.iter().enumerate() {
                        img { src: if i == 0 { book.picture(1) } else { book.cover() }, alt: "", width: "540", height: "540" }
                    }
                }
            }
            section { class: "about", id: "about",
                h2 { "Who are the Psy-Ents?" }
                p { "Say the name out loud and you'll hear it: science. The Psy-Ents are little trees with faces, as small as twigs and very shy. They watch children climb, camp, cook and build, and quietly lend a hand." }
                p { "Each one has a power. Twig hears thoughts. Reed talks to animals. Pip can shrink. The powers are only for fun, and the books never mix them up with the science." }
                dl { class: "legend",
                    div {
                        dt { class: "science", "Orange words" }
                        dd { "are real science. Every book has ten, from gravity to the water cycle, each one something the children in the story see or try." }
                    }
                    div {
                        dt { class: "pretend", "Purple words" }
                        dd { "are pretend powers, just for the story." }
                    }
                    div {
                        dt { "Hidden things" }
                        dd { "wait in the pictures of every book. Look closely." }
                    }
                }
            }
            section { class: "books", id: "books",
                h2 { "All {count} books" }
                p { "Open one and turn its pages: swipe, tap, or use the arrow keys. They're free to read, with nothing to sign up for." }
                Shelf { books: books.clone() }
            }
            section { class: "made", id: "made",
                h2 { "How the books are made" }
                for paragraph in made(&books) {
                    p { "{paragraph}" }
                }
            }
        }
    }
}

/// What the privacy page says, as plain paragraphs.
pub const PRIVACY: [(&str, &str); 4] = [
    (
        "What we collect",
        "Nothing. There is no sign-in, no form, no cookie, no ad, no analytics and nothing from any other company on these pages. The site doesn't save which books you read, on your device or anywhere else. The page you're on shows in the address, so you can come back to it.",
    ),
    (
        "Children",
        "The books are for young children, so the site asks them for nothing and keeps nothing about them.",
    ),
    (
        "Who serves the site",
        "Cloudflare delivers the pages. Like any web host, it sees the internet address a request comes from while it answers, and uses it to deliver the page and to stop attacks. We don't get a list of visitors.",
    ),
    (
        "If you write to us",
        "We have your email address and what you wrote, and use them only to answer you. Ask, and we'll delete them.",
    ),
];

#[component]
pub fn PrivacyPage() -> Element {
    rsx! {
        main { id: "main", class: "plain",
            h1 { "Privacy" }
            for (title , text) in PRIVACY {
                h2 { "{title}" }
                p { "{text}" }
            }
            p { "Questions? Write to " a { href: "mailto:{MAIL}", "{MAIL}" } "." }
        }
    }
}

#[component]
pub fn MissingPage() -> Element {
    rsx! {
        main { id: "main", class: "plain",
            h1 { "This page is hiding too well" }
            p { "We looked closely and couldn't find it." }
            p { a { class: "button", href: "/#books", "See all the books" } }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn book_numbers_are_said_in_runs() {
        assert_eq!(runs(&[1, 2, 3, 4]), "1 to 4");
        assert_eq!(runs(&[1, 2, 3, 4, 9, 10, 11, 12]), "1 to 4 and 9 to 12");
        assert_eq!(runs(&[1, 2, 5, 7, 8]), "1 to 2, 5 and 7 to 8");
    }
}
