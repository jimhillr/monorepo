//! Prerenders each page at release (WEB-101, WEB-201, WEB-306): the
//! bundle's copy of the page for each route gets that route's own title
//! and description, and the header and page the app will draw, rendered
//! from the app's own components with `dioxus-ssr` (the renderer Dioxus
//! 0.7's static generation uses). Search engines and agents read every
//! page's words with no script, and a learner sees the page before the
//! 1 MB wasm has loaded. The app then draws into `#main` as before, and
//! `public/assets/first-paint.js` removes the copy.
//!
//! Release runs it, after `../blue_eel_cloudflare`'s `site_files` has
//! written a copy of `index.html` for each route:
//! `cargo run -- prerender <bundle folder>`. It runs only on the build
//! machine, so none of it is in the wasm.

use crate::components::page_head::{self, Head};
use crate::query_history::QueryKeeping;
use dioxus::document::{Document, NoOpDocument};
use dioxus::prelude::*;
use std::path::Path;
use std::rc::Rc;
use std::{fmt, fs};

/// Each page in the bundle: its file, the address it renders, and its
/// head. `index.html` and `404.html` are the home and wrong-page screens;
/// `site_files` writes the rest, one per route
/// (`../blue_eel_cloudflare/src/site.rs`, `ROUTES`).
pub const PAGES: &[(&str, &str, Head)] = &[
    ("index.html", "/", page_head::HOME),
    ("letter.html", "/letter", page_head::LETTER),
    ("word.html", "/word", page_head::WORD),
    ("capital.html", "/capital", page_head::CAPITAL),
    (
        "congratulations.html",
        "/congratulations",
        page_head::CONGRATULATIONS,
    ),
    ("experts.html", "/experts", page_head::EXPERTS),
    ("admin.html", "/admin", page_head::ADMIN_INBOX),
    ("flags.html", "/flags", page_head::FLAGS),
    ("usage.html", "/usage", page_head::USAGE),
    ("personas.html", "/personas", page_head::PERSONAS),
    (
        "agent-access.html",
        "/agent-access",
        page_head::AGENT_ACCESS,
    ),
    ("start-here.html", "/start-here", page_head::START_HERE),
    ("questions.html", "/questions", page_head::QUESTIONS),
    (
        "support-inbox.html",
        "/support-inbox",
        page_head::SUPPORT_INBOX,
    ),
    (
        "feedback-inbox.html",
        "/feedback-inbox",
        page_head::FEEDBACK_INBOX,
    ),
    (
        "shared-learners.html",
        "/shared-learners",
        page_head::SHARED_LEARNERS,
    ),
    ("tracings.html", "/tracings", page_head::TRACINGS),
    ("feedback.html", "/feedback", page_head::FEEDBACK),
    ("lettering.html", "/lettering", page_head::LETTERING),
    (
        "contact-sheets.html",
        "/contact-sheets",
        page_head::CONTACT_SHEETS,
    ),
    ("setup-links.html", "/setup-links", page_head::SETUP_LINKS),
    (
        "practice-lab.html",
        "/practice-lab",
        page_head::PRACTICE_LAB,
    ),
    ("settings.html", "/settings", page_head::SETTINGS),
    ("sign-in.html", "/sign-in", page_head::SIGN_IN),
    (
        "create-account.html",
        "/create-account",
        page_head::CREATE_ACCOUNT,
    ),
    ("welcome.html", "/welcome", page_head::WELCOME),
    ("session.html", "/session", page_head::START_SESSION),
    ("learners.html", "/learners", page_head::MY_LEARNERS),
    ("data.html", "/data", page_head::DATA),
    ("account.html", "/account", page_head::YOUR_ACCOUNT),
    ("students.html", "/students", page_head::MY_STUDENTS),
    ("sharing.html", "/sharing", page_head::SHARING),
    ("grown-ups.html", "/grown-ups", page_head::GROWN_UPS),
    ("join.html", "/join", page_head::JOIN),
    ("help.html", "/help", page_head::HELP),
    ("privacy.html", "/privacy", page_head::PRIVACY),
    (
        "send-feedback.html",
        "/send-feedback",
        page_head::SEND_FEEDBACK,
    ),
    ("ask.html", "/ask", page_head::ASK_FOR_HELP),
    // Every private link, /support/<id>, is served this page.
    ("support.html", "/support/link", page_head::SUPPORT_REQUEST),
    ("money.html", "/money", page_head::MONEY),
    ("404.html", "/no-such-page", page_head::NOT_FOUND),
];

/// Where `index.html` leaves room for the prerendered page.
pub const PLACEHOLDER: &str = "<div id=\"first-paint\"></div>";

/// What can go wrong prerendering the bundle.
#[derive(Debug)]
pub enum Error {
    /// A page doesn't hold this exactly once.
    Missing(&'static str),
    /// Reading or writing a page.
    Io(String, std::io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(part) => write!(f, "the page should hold `{part}` exactly once"),
            Self::Io(file, e) => write!(f, "{file}: {e}"),
        }
    }
}

impl std::error::Error for Error {}

/// The whole app (header, closed drawers and the page) at `path`.
#[component]
fn AppAt(path: String) -> Element {
    use_hook(|| {
        dioxus::history::provide_history_context(Rc::new(QueryKeeping(Rc::new(
            dioxus::history::MemoryHistory::with_initial_path(&path),
        ))));
    });
    rsx! { crate::Router::<crate::Route> {} }
}

/// The app at `path` as a new learner first sees it, as HTML: nothing is
/// saved on the build machine, so every script the app runs answers
/// nothing. Buttons are disabled until the app's own exist, and element
/// ids are left out so only the app's own elements have them.
#[must_use]
pub fn markup(path: &str) -> String {
    let mut dom = VirtualDom::new_with_props(
        AppAt,
        AppAtProps {
            path: path.to_string(),
        },
    );
    dom.provide_root_context(Rc::new(NoOpDocument) as Rc<dyn Document>);
    dom.rebuild_in_place();
    for _ in 0..50 {
        dom.process_events();
        if dom.render_immediate_to_vec().edits.is_empty() {
            break;
        }
    }
    inert(&dioxus_ssr::render(&dom))
}

/// `html` with every button disabled and hidden from assistive technology
/// (the app's own take over in the frame it draws) and no `id`s.
fn inert(html: &str) -> String {
    let html = html.replace(
        "<button",
        "<button disabled aria-hidden=\"true\" tabindex=\"-1\"",
    );
    let mut out = String::with_capacity(html.len());
    let mut rest = html.as_str();
    while let Some(at) = rest.find(" id=\"") {
        out.push_str(&rest[..at]);
        let value = &rest[at + 5..];
        rest = value.find('"').map_or("", |end| &value[end + 1..]);
    }
    out.push_str(rest);
    out
}

/// `text` for an HTML attribute value or element.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
}

/// Replaces what follows `start` up to the next `end` with `value`.
fn set_between(page: &str, start: &'static str, end: &str, value: &str) -> Result<String, Error> {
    if page.matches(start).count() != 1 {
        return Err(Error::Missing(start));
    }
    let (before, after) = page.split_once(start).ok_or(Error::Missing(start))?;
    let tail = after.find(end).ok_or(Error::Missing(start))?;
    Ok(format!("{before}{start}{value}{}", &after[tail..]))
}

/// `page` (a bundle copy of `index.html`) with `head`'s title and
/// description and `body` in the first-paint placeholder.
///
/// # Errors
///
/// [`Error::Missing`] when the page lacks the title, the description, the
/// Open Graph title or description, or the placeholder.
pub fn fill(page: &str, head: Head, body: &str) -> Result<String, Error> {
    let title = escape(head.title);
    let description = escape(head.description);
    let page = set_between(page, "<title>", "</title>", &title)?;
    let page = set_between(
        &page,
        "<meta name=\"description\" content=\"",
        "\"",
        &description,
    )?;
    let page = set_between(
        &page,
        "<meta property=\"og:title\" content=\"",
        "\"",
        &title,
    )?;
    let page = set_between(
        &page,
        "<meta property=\"og:description\" content=\"",
        "\"",
        &description,
    )?;
    if page.matches(PLACEHOLDER).count() != 1 {
        return Err(Error::Missing(PLACEHOLDER));
    }
    Ok(page.replacen(
        PLACEHOLDER,
        &format!("<div id=\"first-paint\">{body}</div>"),
        1,
    ))
}

/// Prerenders every page of the bundle in `dir`, in place.
///
/// # Errors
///
/// When a page is missing, can't be read or written, or lacks a part
/// [`fill`] needs.
pub fn bundle(dir: &Path) -> Result<(), Error> {
    for &(file, path, head) in PAGES {
        let at = dir.join(file);
        let name = at.display().to_string();
        let page = fs::read_to_string(&at).map_err(|e| Error::Io(name.clone(), e))?;
        let filled = fill(&page, head, &markup(path))?;
        fs::write(&at, filled).map_err(|e| Error::Io(name, e))?;
    }
    Ok(())
}

/// `prerender <bundle folder>`: the exit code, after saying what went
/// wrong.
pub fn run(args: &[String]) -> i32 {
    let [dir] = args else {
        eprintln!("usage: blue_eel prerender <bundle folder>");
        return 2;
    };
    match bundle(Path::new(dir)) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("prerender: {e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const INDEX: &str = include_str!("../index.html");

    /// `index.html` as dx bundles it: the title filled in.
    fn bundled() -> String {
        INDEX.replace("{app_title}", page_head::HOME.title)
    }

    #[test]
    fn every_route_and_the_wrong_page_is_prerendered() {
        // The routes the router has, each with a page.
        for &(_, path, _) in PAGES {
            let route: crate::Route = path.parse().unwrap_or_else(|_| panic!("{path}"));
            if path == "/no-such-page" {
                assert!(matches!(route, crate::Route::NotFound { .. }));
            }
        }
        let words: &[&[&str]] = &[
            &[
                ">Blue Eel</h1>",
                ">Writing made simple!</h2>",
                "href=\"/letter\"",
                ">Try a letter</a>",
                "For grown-ups: what an account adds",
                ">Create a free account</a>",
            ],
            &[
                "Welcome!",
                "Press Start when you are ready to begin.",
                ">Start</button>",
            ],
            &["Welcome!", ">Start</button>"],
            &["Welcome!", ">Start</button>"],
            &["<h1"],
            // The experts' pages and an expert's views, signed out: what
            // each is for and one Sign in (sparkhill decision 0008 item 9).
            &[">Experts</h1>", ">Sign in</button>"],
            &[">Inbox</h1>", ">Sign in</button>"],
            &[">Flags</h1>", ">Sign in</button>"],
            &[">Usage</h1>", ">Sign in</button>"],
            &[">Personas</h1>", ">Sign in</button>"],
            &[">Agent access</h1>", ">Sign in</button>"],
            &[">Start here</h1>", ">Sign in</button>"],
            &[">Questions</h1>", ">Sign in</button>"],
            &[">Support</h1>", ">Sign in</button>"],
            &[">People&#39;s feedback</h1>", ">Sign in</button>"],
            &[">Learners shared with me</h1>", ">Sign in</button>"],
            &[">Tracings</h1>", ">Sign in</button>"],
            &[">Feedback</h1>", ">Sign in</button>"],
            &[">Letters</h1>", ">Sign in</button>"],
            &[">Contact sheets</h1>", ">Sign in</button>"],
            &[">Setup links</h1>", ">Sign in</button>"],
            &[">Practice lab</h1>", ">Sign in</button>"],
            &[">Practice settings</h1>", "name=\"student\""],
            &[">Sign in</h1>", ">Sign in</button>"],
            &[">Create a free account</h1>", ">Create an account</button>"],
            &[">What brings you here?</h1>", ">Sign in</button>"],
            &[">Start a session</h1>", ">Sign in</button>"],
            &[">My learners</h1>", ">Sign in</button>"],
            &[">Data</h1>", ">Sign in</button>"],
            &[">Your account</h1>", ">Sign in</button>"],
            &[">My students</h1>", ">Sign in</button>"],
            &[">Sharing</h1>", ">Sign in</button>"],
            &[
                ">What an account adds</h1>",
                "Parents and guardians",
                "Educators",
                "Reading and handwriting experts",
                ">Create a free account</a>",
            ],
            &[
                ">Invitation</h1>",
                ">The code you were given",
                ">Open the invitation</button>",
            ],
            &[">Help</h1>", ">Getting help</h2>", ">Using Blue Eel</h2>"],
            &[
                ">Privacy</h1>",
                "What we keep when you add a learner",
                "Sharing practice with an expert",
                "To ask about your data, press ",
            ],
            &[">Tell Blue Eel what you think</h1>", ">Send feedback</h2>"],
            &[
                ">Get help with Blue Eel</h1>",
                ">Ask for help</h2>",
                ">Your questions</h2>",
            ],
            &[">Your question to Blue Eel</h1>"],
            &[
                ">Where the money goes</h1>",
                "Blue Eel is free and stays free.",
                "every jimhillr app",
            ],
            &[
                "Sorry, you appear to have turned to the wrong page",
                "(404)",
            ],
        ];
        for ((_, path, _), words) in PAGES.iter().zip(words) {
            let html = markup(path);
            assert!(html.contains("<header"), "{path} has no header");
            assert!(html.contains(">Blue Eel</a>"), "{path}");
            for word in *words {
                assert!(html.contains(word), "{path} lacks {word}: {html}");
            }
            assert_eq!(html.matches("<h1").count(), 1, "{path}: {html}");
        }
    }

    #[test]
    fn the_prerender_takes_no_input_and_runs_no_script() {
        for &(_, path, _) in PAGES {
            let html = markup(path);
            let buttons = html.matches("<button").count();
            assert!(buttons >= 2, "{path} lost the header buttons");
            assert_eq!(
                html.matches("<button disabled aria-hidden=\"true\" tabindex=\"-1\"")
                    .count(),
                buttons,
                "{path}"
            );
            assert!(!html.contains(" id=\""), "{path} repeats the app's ids");
            assert!(!html.contains("<script"), "{path}");
            // Nor do the shared libraries' parts: the policy refuses style
            // attributes (SPK-T15).
            assert!(!html.contains(" style="), "{path} sets a style attribute");
            assert!(!html.contains("role=\"dialog\""), "{path} opened a drawer");
        }
    }

    #[test]
    fn each_page_gets_its_own_head_and_body() {
        let index = bundled();
        assert_eq!(index.matches(PLACEHOLDER).count(), 1);
        for &(_, path, head) in PAGES {
            let page = fill(&index, head, &markup(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
            assert!(page.contains(&format!("<title>{}</title>", head.title)));
            assert!(page.contains(&format!(
                "<meta name=\"description\" content=\"{}\">",
                head.description
            )));
            assert!(page.contains(&format!(
                "<meta property=\"og:title\" content=\"{}\">",
                head.title
            )));
            assert!(page.contains(&format!(
                "<meta property=\"og:description\" content=\"{}\">",
                head.description
            )));
            assert!(page.contains("<div id=\"first-paint\"><div class=\"shell\""));
            assert!(!page.contains(PLACEHOLDER));
            // The app still starts in its own empty root.
            assert!(page.contains("<div id=\"main\"></div>"));
        }
        assert!(matches!(
            fill("<title></title>", page_head::HOME, ""),
            Err(Error::Missing(_))
        ));
        assert_eq!(escape("a \"b\" & <c>"), "a &quot;b&quot; &amp; &lt;c>");
    }

    #[test]
    fn prerender_fills_a_bundle_in_place() {
        let dir = std::env::temp_dir().join(format!("blue-eel-prerender-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e}"));
        let arg = dir.display().to_string();
        // A bundle with no pages fails and says which.
        assert_eq!(run(std::slice::from_ref(&arg)), 1);
        for &(file, _, _) in PAGES {
            fs::write(dir.join(file), bundled()).unwrap_or_else(|e| panic!("{e}"));
        }
        assert_eq!(run(std::slice::from_ref(&arg)), 0);
        let letter = fs::read_to_string(dir.join("letter.html")).unwrap_or_default();
        assert!(letter.contains("<title>Letter practice · Blue Eel</title>"));
        let home = fs::read_to_string(dir.join("index.html")).unwrap_or_default();
        assert!(home.contains(">Try a letter</a>"));
        assert!(letter.contains("Welcome!"));
        // Run twice, it finds no placeholder rather than prerendering twice.
        assert_eq!(run(std::slice::from_ref(&arg)), 1);
        assert_eq!(run(&[]), 2);
        let _ = fs::remove_dir_all(&dir);
    }
}
