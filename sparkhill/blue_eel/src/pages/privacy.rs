//! Blue Eel's privacy page (sparkhill decision 0006 items 6 and 13): what
//! stays on the device, then the learner notice item by item, as guardian
//! mode's My learners shows it, then how sharing with an expert works
//! (decision 0006 item 5), and what a teacher's invitation asks
//! for, in its own words (item 10), and who reads what
//! the domain experts write (expert feedback phase 4), and how long what
//! people send us is kept (PRIV-307). The
//! notice is compiled in from `../docs/privacy/learner-notice.toml`
//! (`build.rs`), and release
//! prerenders the page (`src/prerender.rs`), so it reads the same with no
//! script and links nowhere off Blue Eel's origin: questions about privacy
//! go to Ask for help (standards decision 0055 item 4).

use crate::Route;
use crate::components::my_learners::NoticeList;
use crate::components::page_head::{self, PageHead};
use crate::components::your_account::AT_ONCE;
use crate::device::{local_get, local_remove, local_set};
use crate::guardian_mode::wire::{InvitationKind, NoticeItem};
use crate::pages::join::words_of;
use crate::usage::NOT_COUNTED;
use design_system_dioxus::Copyright;
use dioxus::document::eval;
use dioxus::prelude::*;

include!(concat!(env!("OUT_DIR"), "/notice.rs"));

/// Where the device's part is kept, and what deletes all of it: the browser's
/// storage, or the native app's file (`src/native/kept_file.rs`).
const KEPT_IN: &str = if cfg!(feature = "native") {
    "in this app on this device, in a file only the person signed in to the device can read"
} else {
    "in this browser on this device"
};
const DELETE_ALL: &str = if cfg!(feature = "native") {
    "deleting the folder blueeel, where this device keeps its apps' data,"
} else {
    "clearing the browser's site data for Blue Eel"
};

/// What stays after an account is erased (PRIV-304), and how long a backup
/// can hold it (PRIV-403).
const STAYS: &str = "Four things stay after that. The history of each learner, which says with \
    your account's ID what you agreed to and when, for three \
    years. For an expert, or anyone who asked to be one, the log of who had which access and when \
    notes, answers and tracings changed, by account ID, never what they said, for three years. A record that an account was \
    deleted, with the dates and a one-way fingerprint of its ID, never a name or email, for 400 \
    days. And locked backups, for up to a year: nobody can read or change one, and restoring one \
    first deletes again everything deleted since. What you sent with Send feedback or Ask for \
    help isn't linked to your account, so deleting it doesn't delete them.";

/// How long the experts' notes and answers are kept: they belong to an
/// account, so they follow it, not the 2 years of [`FEEDBACK_KEPT`].
const EXPERTS_KEPT: &str = "An expert's notes and answers stay until the expert deletes their \
    account or what Blue Eel keeps about them.";

/// How long Send feedback is kept (PRIV-307). The Worker's daily sweep does
/// it, and a test there (`src/help_desk.rs`) reads these words.
const FEEDBACK_KEPT: &str = "Send feedback keeps what you picked and typed, the page you came from \
    and Blue Eel's version, never who you are. It is kept for about 2 years, so there is time to \
    use it, then deleted. Only Blue Eel's admin reads it.";

/// How long Ask for help is kept (`feedback_worker::sweep_support`).
const HELP_KEPT: &str = "Ask for help keeps your question and its answers. A question closes 30 \
    days after our answer if you don't reply, and is deleted about 12 months after it closes.";

/// What is counted when a page opens (sparkhill decision 0010). The
/// website's code (`src/usage.rs`) and the Worker's
/// (`../blue_eel_manage_worker/src/usage.rs`) do exactly this.
const COUNTED: &str = "When someone opens Blue Eel's website or comes back to it after half an hour, \
    the page tells our own server so, and nothing else. We keep two numbers for each day: how many \
    visitors and how many visits. It uses no cookie and keeps nothing in the browser. To count a \
    visitor once, the server mixes the internet address and the browser's name with a random number, \
    keeps only a scrambled tally that nobody can be read from, and deletes it at the end of the day \
    (midnight UTC). The address is never stored.";

/// When a learner's use is never counted (`usage::counts`).
const NEVER_COUNTED: &str = "Nothing is counted or sent this way during a learner's session. A \
    browser that sends Do Not Track or Global Privacy Control isn't counted this way, and neither is \
    anyone in the app for tablets and computers.";

/// The adults' total (`usage::adults` in the Worker). It is counted from a
/// date the learner notice says Blue Eel keeps, so nothing a browser sends
/// changes it.
const ADULTS: &str = "We also count how many guardians and educators used Blue Eel in the last 30 \
    days. That count uses only the date Blue Eel already keeps of when you last signed in, on the \
    website or in the app, and sends nothing new from your browser, so it includes you even if \
    your browser asks not to be tracked. We keep only the total, never who was in it.";

/// The end of [`NEVER_COUNTED`] on the website: the native app counts
/// nothing, so it has no button.
const TO_STOP: &str = " To stop it in this browser, press the button.";

/// What a crash report holds (`usage::crash_body`), and for how long.
const CRASHES: &str = "If a page breaks while a grown-up is signed in and no learner's session is \
    running, the page tells our server its name (such as Sharing), the line of our code where it \
    stopped and Blue Eel's version. It never sends what the error said, what is on the page, or who \
    is signed in. We keep how often each happened for 90 days.";

/// The notice's items, as the Worker sends them to My learners.
#[must_use]
pub fn notice_items() -> Vec<NoticeItem> {
    NOTICE
        .iter()
        .map(|&(level, says)| NoticeItem {
            level,
            says: says.to_owned(),
        })
        .collect()
}

/// Stops or starts counting this browser: one word kept in it, which the
/// page reads before it sends anything (`usage.rs`).
#[component]
fn CountedHere() -> Element {
    let mut stopped = use_signal(|| false);
    use_future(move || async move {
        let kept = eval(&local_get(NOT_COUNTED)).join::<String>().await;
        stopped.set(kept.is_ok_and(|kept| !kept.is_empty()));
    });
    let turn = move |_| {
        let stop = !stopped();
        eval(&if stop {
            local_set(NOT_COUNTED, "yes")
        } else {
            local_remove(NOT_COUNTED)
        });
        stopped.set(stop);
    };
    rsx! {
        p { class: "eel-plain", role: "status",
            if stopped() { "This browser isn't counted." } else { "This browser is counted." }
        }
        button { r#type: "button", class: "eel-button-quiet", onclick: turn,
            if stopped() { "Count this browser" } else { "Don't count this browser" }
        }
    }
}

#[component]
pub fn Privacy() -> Element {
    let asked = words_of(InvitationKind::FollowLearner);
    rsx! {
        PageHead { head: page_head::PRIVACY.head }
        article {
            class: "page privacy eel-page eel-page-words eel-page-wide",
            h1 { class: "eel-plain eel-teal", "Privacy" }
            p { class: "eel-plain",
                "Blue Eel is free, shows no ads and never follows anyone around. This page says what it keeps, where, and for how long."
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-device",
                h2 { id: "privacy-device", class: "eel-heading eel-heading-4", "On this device" }
                p { class: "eel-plain",
                    "A learner's name, settings, progress and tracings stay {KEPT_IN}. Blue Eel sends none of it anywhere unless a guardian shares a learner's practice with an expert or teacher (below). Forget this learner in Practice settings deletes one learner's data; a guardian deletes theirs from this device on Data, with Clear from this tablet or by deleting the learner; {DELETE_ALL} deletes everything."
                }
                p { class: "eel-plain",
                    "Accounts are for adults, so we ask what year you were born before you make one. We never keep the year. If you're too young, nothing is sent to us: this device only remembers, for one day, not to ask again."
                }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-guardians",
                h2 { id: "privacy-guardians", class: "eel-heading eel-heading-4", "If a guardian signs in" }
                p { class: "eel-plain",
                    "A parent or legal guardian can sign in with a jimhillr account to add learners and start timed learner sessions. Only adults sign in; learners never have an account. Blue Eel then keeps:"
                }
                NoticeList { items: notice_items() }
                p { class: "eel-note",
                    "Notice version {NOTICE_VERSION}. When it changes, guardians are asked again before anything new is kept. This wording is a draft until our legal review approves it."
                }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-sharing",
                h2 { id: "privacy-sharing", class: "eel-heading eel-heading-4", "Sharing practice with an expert" }
                p { class: "eel-plain",
                    "Nothing is shared unless a learner's guardian approves it, for one learner and one expert or teacher, after reading what sharing keeps (above), and the expert or teacher then uploads the consent form the guardian signed: only then is anything shared. A share ends after 90 days for an expert or the next 31 July for a teacher, and the guardian can stop it at any time. Each share, open and stop is in the learner's history."
                }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-teacher",
                h2 { id: "privacy-teacher", class: "eel-heading eel-heading-4", "If your child's teacher invites you" }
                p { class: "eel-plain",
                    "A teacher never adds a child. They hand you a link, and you share one learner with that one teacher, from your own account. Nothing is shared until then, and each teacher sees only what you share with them."
                }
                if let Some(asked) = asked {
                    h3 { class: "eel-heading eel-heading-3", "If you accept" }
                    ul { class: "eel-plain",
                        for (i, says) in asked.shares.iter().enumerate() { li { key: "{i}", "{says}" } }
                    }
                    h3 { class: "eel-heading eel-heading-3", "Never shared" }
                    ul { class: "eel-plain",
                        for (i, says) in asked.never.iter().enumerate() { li { key: "{i}", "{says}" } }
                    }
                }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-experts",
                h2 { id: "privacy-experts", class: "eel-heading eel-heading-4", "What Blue Eel's experts write" }
                p { class: "eel-plain",
                    "Blue Eel's domain experts, adults the admin chose, leave notes on the letters and the practice and answer Blue Eel's questions. Blue Eel keeps their words with the name they signed in with, and the other experts see both. Nothing about a learner is part of a note or an answer."
                }
                p { class: "eel-plain",
                    "The admin can let an agent, an AI assistant that works on Blue Eel, read the notes and answers for one hour at a time to write to-dos. It sees a label such as expert-1, never a name, an email or an account, and it can't change anything. The words stay stored in Blue Eel. An agent never sees a learner's practice this way."
                }
                p { class: "eel-plain", "{EXPERTS_KEPT}" }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-messages",
                h2 { id: "privacy-messages", class: "eel-heading eel-heading-4", "What you send us" }
                p { class: "eel-plain", "{FEEDBACK_KEPT}" }
                p { class: "eel-plain", "{HELP_KEPT}" }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-counts",
                h2 { id: "privacy-counts", class: "eel-heading eel-heading-4", "How we count use" }
                p { class: "eel-plain", "{COUNTED}" }
                p { class: "eel-plain",
                    "{NEVER_COUNTED}"
                    if cfg!(not(feature = "native")) {
                        "{TO_STOP}"
                    }
                }
                p { class: "eel-plain", "{ADULTS}" }
                p { class: "eel-plain", "{CRASHES}" }
                if cfg!(not(feature = "native")) {
                    CountedHere {}
                }
                p { class: "eel-plain",
                    "Only Blue Eel's admin sees these numbers. We use them to know what Blue Eel costs to run and what to fix, never for ads and never to contact or recognize anyone, and no other company gets them."
                }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-choices",
                h2 { id: "privacy-choices", class: "eel-heading eel-heading-4", "Privacy choices" }
                p { class: "eel-plain",
                    "Every grown-up with an account can save a copy of what Blue Eel keeps about them, and delete it, on "
                    Link { to: Route::YourAccount {}, class: "text-link", "Your account" }
                    ": the whole jimhillr account, or only what Blue Eel keeps. No form and no waiting for us. A guardian can also save or delete one learner's data on "
                    Link { to: Route::Data {}, class: "text-link", "Data" }
                    "."
                }
                p { class: "eel-plain",
                    "Delete your account and everything is hidden at once. You can sign in for 90 days and keep it, or erase it straight away. {AT_ONCE}"
                }
                p { class: "eel-plain", "{STAYS}" }
            }
            section { class: "eel-card eel-card-2", "aria-labelledby": "privacy-help",
                h2 { id: "privacy-help", class: "eel-heading eel-heading-4", "Questions" }
                p { class: "eel-plain",
                    "To ask about your data, press "
                    Link { to: Route::AskForHelp {}, class: "text-link", "Ask for help" }
                    " and pick Privacy and my data. You don't sign in or give an email or a name: you get a private link where the answer appears. Please don't write a learner's name."
                }
                Link { to: Route::Home {}, class: "text-link", "Back to Blue Eel" }
            }
            footer { class: "page-copyright", Copyright {} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The page's words as a reader sees them.
    fn text(html: &str) -> String {
        html.replace("&#39;", "'")
            .replace("&quot;", "\"")
            .replace("&amp;", "&")
    }

    #[test]
    fn the_page_says_agents_read_what_experts_write_without_names() {
        let page = text(&crate::prerender::markup("/privacy"));
        assert!(page.contains("What Blue Eel's experts write"));
        assert!(page.contains("read the notes and answers for one hour at a time"));
        assert!(page.contains("never a name, an email or an account"));
    }

    #[test]
    fn the_page_says_every_notice_item_and_how_sharing_works() {
        let page = text(&crate::prerender::markup("/privacy"));
        assert_eq!(NOTICE.len(), notice_items().len());
        assert!(NOTICE.iter().any(|&(level, _)| level == 0));
        assert!(NOTICE.iter().any(|&(level, _)| level == 2));
        for (_, says) in NOTICE {
            assert!(page.contains(says), "missing notice item: {says}");
        }
        assert!(page.contains("uploads the consent form the guardian signed"));
        assert!(page.contains(&format!("Notice version {NOTICE_VERSION}.")));
    }

    /// The words match what the code does (sparkhill decision 0010).
    #[test]
    fn the_page_says_what_is_counted_and_what_a_crash_report_holds() {
        let page = text(&crate::prerender::markup("/privacy"));
        for says in [COUNTED, NEVER_COUNTED, ADULTS, CRASHES] {
            assert!(page.contains(says), "missing: {says}");
        }
        assert!(!page.contains("no analytics"));
        // The adults' total is on, so the page has to say it is.
        let vars = include_str!("../../../blue_eel_manage_worker/wrangler.toml");
        assert!(vars.contains("\nCOUNT_ADULTS = \"on\"\n"));
        assert_eq!(telemetry_visits::page::AWAY_MS, 30 * 60 * 1000);
        let worker = include_str!("../../../blue_eel_manage_worker/src/usage/crash.rs");
        assert!(worker.contains("pub const KEEP_DAYS: u64 = 90;"));
        // Three facts about a crash, and no room for a fourth.
        let sent: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&crate::usage::crash_body("sharing", "src/grants.rs:88"))
                .expect("an object");
        assert_eq!(sent.len(), 3);
    }

    /// The native app counts nothing, so it offers nothing to stop.
    #[test]
    fn a_browser_can_be_left_out_of_the_count() {
        let html = text(&crate::prerender::markup("/privacy"));
        let website = cfg!(not(feature = "native"));
        for words in [">Don't count this browser</button>", TO_STOP] {
            assert_eq!(html.contains(words), website, "{words}");
        }
        // What the button keeps, `usage.send` reads first.
        let device = include_str!("../device.js");
        assert!(device.contains("'usage.send'(kept, path, body)"));
        assert!(device.contains("store('local').getItem(kept)"));
    }

    #[test]
    fn the_page_says_how_long_what_people_send_is_kept() {
        let page = text(&crate::prerender::markup("/privacy"));
        for says in [FEEDBACK_KEPT, HELP_KEPT, EXPERTS_KEPT] {
            assert!(page.contains(says), "missing: {says}");
        }
    }

    #[test]
    fn the_page_says_how_to_delete_and_what_stays() {
        let html = crate::prerender::markup("/privacy");
        assert!(html.contains("href=\"/account\""));
        assert!(html.contains("href=\"/data\""));
        let page = text(&html);
        assert!(page.contains(AT_ONCE) && page.contains(STAYS));
        // Deleting is a button, never a message to us (PRIV-201).
        assert!(!page.contains("have it deleted"));
    }

    #[test]
    fn the_page_says_what_a_teacher_asks_for_as_their_invitation_does() {
        let page = text(&crate::prerender::markup("/privacy"));
        assert!(page.contains("A teacher never adds a child."));
        let asked = words_of(InvitationKind::FollowLearner).expect("the notice has it");
        for says in asked.shares.iter().chain(asked.never) {
            assert!(page.contains(says), "missing: {says}");
        }
        assert!(!page.to_lowercase().contains("school terms"));
    }

    #[test]
    fn the_notice_is_the_one_the_worker_compiles_in() {
        let file = include_str!("../../../docs/privacy/learner-notice.toml");
        assert!(file.contains(&format!("version = {NOTICE_VERSION}\n")));
        assert_eq!(file.matches("[[item]]").count(), NOTICE.len());
    }

    #[test]
    fn the_page_sends_questions_to_ask_for_help() {
        let html = crate::prerender::markup("/privacy");
        let (_, questions) = html
            .split_once(">Questions</h2>")
            .expect("the Questions card");
        assert!(questions.contains("href=\"/ask\""));
        let subjects = crate::help_desk::subjects();
        let subject = subjects
            .iter()
            .find(|topic| topic.id == "privacy")
            .expect("Ask for help's privacy subject");
        assert!(text(questions).contains(&format!("pick {}.", subject.label)));
    }

    #[test]
    fn the_page_links_only_to_blue_eel() {
        // Skip to content (`#content`) stays on the page.
        let page = crate::prerender::markup("/privacy");
        for link in page.split("href=\"").skip(1) {
            let to = link.split('"').next().unwrap_or_default();
            // `//host` is another site, though it starts with a slash.
            assert!(
                (to.starts_with('/') && !to.starts_with("//")) || to.starts_with('#'),
                "the privacy page links to {to}"
            );
        }
        assert!(!page.to_lowercase().contains("github"));
    }
}
