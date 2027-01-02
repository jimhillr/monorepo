//! **Flag this**: a note about a part or an arrow, as a finished issue file
//! to paste into the project chat (pane decision 0005, "Flags"). Pane can't
//! write to the repo yet, so an agent files it.

use dioxus::prelude::*;
use pane_model::system_map::page::{Level, MapBox};

use super::{Opened, View, label};

/// Where pane is live, so the link in the file opens for anyone who can
/// sign in, also when the flag was made on a local copy.
const LIVE: &str = "https://pane.jimhillr.com";

/// What is flagged: the words and the project the issue file needs.
#[derive(Clone, Debug, PartialEq)]
pub struct Subject {
    /// `Live Worker`, or `Live Worker to Scores`.
    title: String,
    /// What it is: its live name and who runs it.
    facts: Vec<String>,
    /// The project folder whose `issues/` the file goes in.
    project: String,
    /// The view's address on the live site.
    pub(super) link: String,
}

impl Subject {
    pub fn new(opened: &Opened, level: &Level, view: &View) -> Self {
        let (title, facts, from) = match opened {
            Opened::Box(b) => (b.label.clone(), facts(b), Some(&**b)),
            Opened::Arrow(a) => {
                let (from, to) = (label(level, &a.from), label(level, &a.to));
                (format!("{from} to {to}"), vec![], level.find(&a.from))
            }
        };
        Self {
            title: one_line(&title),
            facts,
            project: project(from, level),
            link: link(view),
        }
    }

    /// The file's path. Two flags of one part on one day get the same one;
    /// the agent filing the second sees the first.
    fn path(&self, day: &str) -> String {
        let words: Vec<String> = self
            .title
            .split(|c: char| !c.is_ascii_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_ascii_lowercase)
            .collect();
        format!("{}/issues/flag-{}-{day}.md", self.project, words.join("-"))
    }

    /// The finished issue file. Every line of the note is a quote, so none
    /// can end the front matter, start another or read as the file's own
    /// words.
    fn file(&self, note: &str, day: &str) -> String {
        let facts = match self.facts.as_slice() {
            [] => String::new(),
            facts => format!(" ({})", facts.join(", ")),
        };
        let quote: Vec<String> = note.trim().lines().map(quoted).collect();
        format!(
            "---\nkind: todo\npriority: priority\nadded: {day}\n---\n\n\
             Flagged on pane's System map: **{}**{facts}, [this view]({}).\n\n{}\n",
            self.title,
            self.link,
            quote.join("\n"),
        )
    }

    /// The message to paste: where the file goes, then the file.
    fn request(&self, note: &str, day: &str) -> String {
        let (path, file) = (self.path(day), self.file(note, day));
        let fence = fence(&file);
        format!(
            "Please open a PR that adds {path}, flagged on pane's System page:\n\n\
             {fence}markdown\n{file}{fence}\n"
        )
    }
}

fn quoted(line: &str) -> String {
    let line = one_line(line);
    if line.is_empty() {
        ">".to_owned()
    } else {
        format!("> {line}")
    }
}

/// `text` with every control character, line breaks included, as a space.
fn one_line(text: &str) -> String {
    let spaced = text.replace(
        |c: char| c.is_control() || "\u{2028}\u{2029}".contains(c),
        " ",
    );
    spaced.trim_end().to_owned()
}

/// A code fence longer than any run of backticks in `text`, so nothing in
/// it can end the block.
fn fence(text: &str) -> String {
    let longest = text
        .split(|c| c != '`')
        .map(str::len)
        .max()
        .unwrap_or_default();
    "`".repeat(longest.max(2) + 1)
}

fn facts(b: &MapBox) -> Vec<String> {
    let name = b.part.as_ref().map(|p| format!("`{}`", one_line(&p.name)));
    let run_by = b.runs_on.first().map(|v| format!("run by {}", one_line(v)));
    name.into_iter()
        .chain([one_line(&b.what)].into_iter().filter(|w| !w.is_empty()))
        .chain(run_by)
        .collect()
}

/// The project that owns what is flagged: the one that declares the part,
/// then the one whose level it lives on. Between two planes there is none,
/// and the map itself is pane's.
fn project(from: Option<&MapBox>, level: &Level) -> String {
    let of_level = |id: &str| id.split_once('/').map(|(_, project)| project.to_owned());
    let of_box = from.and_then(|b| {
        let declares = b.part.as_ref().and_then(|p| p.projects.first().cloned());
        let home = b.elsewhere.as_ref().and_then(|home| of_level(&home.level));
        declares
            .or(home)
            .or_else(|| b.opens.then(|| of_level(&b.id)).flatten())
    });
    of_box
        .or_else(|| of_level(&level.id))
        .unwrap_or_else(|| "pane".to_owned())
}

/// The view's address, with what would end a Markdown link escaped.
fn link(view: &View) -> String {
    let route = view.clone().route().to_string();
    let route = route
        .replace('(', "%28")
        .replace(')', "%29")
        .replace('>', "%3E")
        .replace('<', "%3C");
    format!("{LIVE}{route}")
}

/// The note, and the button that copies the request. It starts over for
/// each part: give it a `key`.
#[component]
pub fn Flag(subject: Subject) -> Element {
    let mut note = use_signal(String::new);
    let mut copied = use_signal(|| false);
    let empty = note.read().trim().is_empty();
    let request = subject.request(&note.read(), &crate::today());
    let preview = request.clone();
    rsx! {
        details { class: "flag", "data-testid": "system-flag",
            summary { "Flag this" }
            label {
                "What is wrong, or should change?"
                textarea {
                    rows: 3,
                    value: "{note}",
                    oninput: move |e| {
                        note.set(e.value());
                        copied.set(false);
                    },
                    // Escape closes the details, which would lose the note.
                    onkeydown: move |e| e.stop_propagation(),
                }
            }
            button {
                r#type: "button",
                disabled: empty,
                onclick: move |_| {
                    crate::browser::copy(&request);
                    copied.set(true);
                },
                "Copy the to-do"
            }
            if copied() {
                p { role: "status", "Copied. Paste it in the project chat." }
            }
            if !empty {
                details {
                    summary { "What is copied" }
                    pre { "data-testid": "system-flag-request", "{preview}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::system_map::page::{Home, MapArrow, PartFacts};

    fn worker() -> MapBox {
        MapBox {
            id: "worker:live".into(),
            label: "Live Worker".into(),
            what: "Worker".into(),
            runs_on: vec!["Cloudflare".into()],
            part: Some(PartFacts {
                name: "jhr-sv-p1-x".into(),
                projects: vec!["bear_down".into()],
                ..PartFacts::default()
            }),
            ..MapBox::default()
        }
    }

    fn level() -> Level {
        let scores = MapBox {
            id: "outside:bear_down/scores".into(),
            label: "Scores".into(),
            ..MapBox::default()
        };
        Level {
            id: "product/bear_down".into(),
            boxes: vec![worker(), scores],
            ..Level::default()
        }
    }

    fn view(open: &str) -> View {
        View {
            at: "product/bear_down".into(),
            vendor: None,
            open: Some(open.into()),
        }
    }

    fn part() -> Subject {
        let opened = Opened::Box(Box::new(worker()));
        Subject::new(&opened, &level(), &view("worker:live"))
    }

    #[test]
    fn a_flag_is_a_finished_issue_file() {
        let request = part().request("Why does it\nkeep the key?", "2027-01-01");
        let link = part().link;
        assert_eq!(
            request,
            format!(
                "Please open a PR that adds bear_down/issues/flag-live-worker-2027-01-01.md, flagged on pane's System page:\n\n\
                 ```markdown\n---\nkind: todo\npriority: priority\nadded: 2027-01-01\n---\n\n\
                 Flagged on pane's System map: **Live Worker** (`jhr-sv-p1-x`, Worker, run by Cloudflare), [this view]({link}).\n\n\
                 > Why does it\n> keep the key?\n```\n"
            )
        );
    }

    #[test]
    fn a_note_cannot_change_the_front_matter_or_end_the_block() {
        let note = "---\npriority: user-hazard\r---\n\n````\n```\u{2028}kind: fix";
        let request = part().request(note, "2027-01-01");
        // A block opens and closes with five backticks: the note has four.
        let block = request.split("`````markdown\n").nth(1).unwrap_or_default();
        let file = block.strip_suffix("`````\n").unwrap_or_default();
        let body = file.splitn(3, "---\n").nth(2).unwrap_or_default();
        let note: Vec<&str> = body.lines().skip(3).collect();
        assert_eq!(
            note,
            [
                "> ---",
                "> priority: user-hazard ---",
                ">",
                "> ````",
                "> ``` kind: fix"
            ]
        );
        assert_eq!(file.matches("\n---\n").count(), 1);
    }

    #[test]
    fn an_arrow_goes_to_the_project_that_calls() {
        let arrow = MapArrow {
            from: "worker:live".into(),
            to: "outside:bear_down/scores".into(),
            links: vec![],
        };
        let view = view(&arrow.id());
        let subject = Subject::new(&Opened::Arrow(arrow), &level(), &view);
        assert_eq!(
            subject.path("2027-01-01"),
            "bear_down/issues/flag-live-worker-to-scores-2027-01-01.md"
        );
        assert!(!subject.link.contains('>'), "{}", subject.link);
    }

    #[test]
    fn what_no_project_declares_goes_to_the_one_it_is_shown_in() {
        let outside = MapBox::default();
        let level = |id: &str| Level {
            id: id.into(),
            ..Level::default()
        };
        assert_eq!(project(Some(&outside), &level("dev/forge")), "forge");
        assert_eq!(project(None, &level("dev")), "pane");
        let next_door = MapBox {
            elsewhere: Some(Home {
                level: "shared/auth_sdk".into(),
                title: "auth_sdk".into(),
            }),
            ..MapBox::default()
        };
        assert_eq!(project(Some(&next_door), &level("dev/pane")), "auth_sdk");
        let whole = MapBox {
            id: "product/cookbook".into(),
            opens: true,
            ..MapBox::default()
        };
        assert_eq!(project(Some(&whole), &level("product")), "cookbook");
    }

    #[test]
    fn the_link_opens_the_same_view() {
        let link = part().link;
        let route = link.strip_prefix(LIVE).unwrap_or_default();
        let read = route.parse::<crate::route::Route>().ok();
        assert_eq!(read, Some(view("worker:live").route()));
    }
}
