//! Every page of Blue Eel's website, one entry each: what its file is
//! called, the address the app draws, its title and description, whether
//! search lists it, and words a test looks for on it (FTM-104 in
//! `../../../standards/docs/files-that-merge.md`).
//!
//! Three crates compile this one file, so it uses nothing but Rust itself:
//! the app (titles and the prerender), `../../blue_eel_cloudflare` (the
//! page copies, their cache rules and the sitemap) and
//! `../../blue_eel_manage_worker` (the page names a crash report may send).
//!
//! A new page is a route in `main.rs` and an entry here, in its sorted
//! place. Tests fail when one has no other. A page the left bar links is
//! also one entry in `actor.rs`.

// Each crate reads the parts it needs, and only the tests read `words`.
#![allow(dead_code)]

/// A page's `<title>` and `<meta name="description">` (WEB-101): the title
/// names the page, then the site, and the description says what the page
/// offers in 70 to 160 characters, so no two pages share either.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Head {
    pub title: &'static str,
    pub description: &'static str,
}

/// What search engines are told about a page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Search {
    /// The sitemap lists it (WEB-105).
    Listed,
    /// Not in the sitemap, and nothing stops a search finding it.
    Unlisted,
    /// Its header asks to be left out: a form, or a signed-in adult's page.
    KeptOut,
}

/// One page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Page {
    /// Its file in the bundle, without `.html`: the first word of its
    /// address, but for `index` and `404`.
    pub name: &'static str,
    /// The address the prerender draws.
    pub path: &'static str,
    pub head: Head,
    pub search: Search,
    /// What its prerendered HTML holds, for someone signed out.
    pub words: &'static [&'static str],
}

impl Page {
    /// Whether it is served at its own address, as every page is but the
    /// start page (`/`) and the wrong-page screen.
    #[must_use]
    pub fn is_route(&self) -> bool {
        !matches!(self.name, "index" | "404")
    }
}

/// The pages with an address of their own, such as `/letter`.
pub fn routes() -> impl Iterator<Item = &'static Page> {
    ALL.iter().filter(|page| page.is_route())
}

/// Makes each entry a constant, and the two lists from all of them.
macro_rules! pages {
    ($($(#[$doc:meta])* $id:ident {
        name: $name:literal,
        path: $path:literal,
        title: $title:literal,
        description: $description:literal,
        search: $search:ident,
        words: $words:expr,
    })*) => {
        $($(#[$doc])* pub const $id: Page = Page {
            name: $name,
            path: $path,
            head: Head { title: $title, description: $description },
            search: Search::$search,
            words: $words,
        };)*

        /// Every page, by the name of its constant.
        pub const ALL: &[Page] = &[$($id),*];

        /// Every page's `name` alone, for the Worker, which needs no more.
        pub const NAMES: &[&str] = &[$($name),*];
    };
}

pages! {
    /// The admin's home, their Inbox (standards decision 0055 item 8).
    ADMIN_INBOX {
        name: "admin",
        path: "/admin",
        title: "Inbox · Blue Eel experts",
        description: "For Blue Eel's admin: how many support requests, pieces of feedback and requests to be an expert wait, and where to answer them.",
        search: KeptOut,
        words: &[
            ">Inbox</h1>",
            ">Sign in</button>",
        ],
    }

    AGENT_ACCESS {
        name: "agent-access",
        path: "/agent-access",
        title: "Agent access · Blue Eel experts",
        description: "For Blue Eel's admin: let an agent read the experts' notes and answers, without names, for one hour, and end it at any time.",
        search: KeptOut,
        words: &[
            ">Agent access</h1>",
            ">Sign in</button>",
        ],
    }

    ASK_FOR_HELP {
        name: "ask",
        path: "/ask",
        title: "Ask for help · Blue Eel",
        description: "Ask Blue Eel a question without an email or a name, and read the answer on a private link that only you have.",
        search: KeptOut,
        words: &[
            ">Get help with Blue Eel</h1>",
            ">Ask for help</h2>",
            ">Your questions</h2>",
        ],
    }

    CAPITAL {
        name: "capital",
        path: "/capital",
        title: "Capital practice · Blue Eel",
        description: "Capital practice: watch each capital letter being drawn and trace it, the last level before you graduate from Blue Eel.",
        search: Listed,
        words: &[
            "Welcome!",
            ">Start</button>",
        ],
    }

    /// Reached only by finishing a level, so search doesn't list it.
    CONGRATULATIONS {
        name: "congratulations",
        path: "/congratulations",
        title: "Congratulations · Blue Eel",
        description: "You have finished every Blue Eel level, from letters to words to capitals. Start over any time to practice writing again.",
        search: Unlisted,
        words: &["<h1"],
    }

    CONTACT_SHEETS {
        name: "contact-sheets",
        path: "/contact-sheets",
        title: "Contact sheets · Blue Eel experts",
        description: "For a Blue Eel expert: every letter of one lettering version on a single sheet, to compare side by side or print.",
        search: KeptOut,
        words: &[
            ">Contact sheets</h1>",
            ">Sign in</button>",
        ],
    }

    CREATE_ACCOUNT {
        name: "create-account",
        path: "/create-account",
        title: "Create a free account · Blue Eel",
        description: "A free account for the grown-ups around a learner: what it adds for parents and guardians, educators and experts. Practice needs none.",
        search: KeptOut,
        words: &[
            ">Create a free account</h1>",
            ">Create an account</button>",
        ],
    }

    DATA {
        name: "data",
        path: "/data",
        title: "Data · Blue Eel",
        description: "Everything Blue Eel keeps about each learner you look after: see it, save a copy, correct it, pause sessions or delete it.",
        search: KeptOut,
        words: &[
            ">Data</h1>",
            ">Sign in</button>",
        ],
    }

    EXPERTS {
        name: "experts",
        path: "/experts",
        title: "Experts · Blue Eel",
        description: "Where Blue Eel's domain experts sign in to review the letters at each lettering version, leave feedback and upload tracings.",
        search: KeptOut,
        words: &[
            ">Experts</h1>",
            ">Sign in</button>",
        ],
    }

    FEEDBACK {
        name: "feedback",
        path: "/feedback",
        title: "Feedback · Blue Eel experts",
        description: "For a Blue Eel expert: every note the experts left on every letter, by lettering version, with replies and what was done.",
        search: KeptOut,
        words: &[
            ">Feedback</h1>",
            ">Sign in</button>",
        ],
    }

    /// The admin's inbox (user feedback phase 6).
    FEEDBACK_INBOX {
        name: "feedback-inbox",
        path: "/feedback-inbox",
        title: "People's feedback · Blue Eel experts",
        description: "For Blue Eel's admin: everything people sent with Send feedback, newest first, by what it is about and how it went.",
        search: KeptOut,
        words: &[
            ">People&#39;s feedback</h1>",
            ">Sign in</button>",
        ],
    }

    FLAGS {
        name: "flags",
        path: "/flags",
        title: "Flags · Blue Eel experts",
        description: "For Blue Eel's admin: turn a feature on for everyone, for no one, or only for the experts listed, with a reason for each change.",
        search: KeptOut,
        words: &[
            ">Flags</h1>",
            ">Sign in</button>",
        ],
    }

    GROWN_UPS {
        name: "grown-ups",
        path: "/grown-ups",
        title: "What an account adds · Blue Eel",
        description: "Learners practice free with no account. A free account lets parents keep each learner's place, educators make programs and experts review.",
        search: Listed,
        words: &[
            ">What an account adds</h1>",
            "Parents and guardians",
            "Educators",
            "Reading and handwriting experts",
            ">Create a free account</a>",
        ],
    }

    /// The user guide, compiled into the app (`pages/help.rs`).
    HELP {
        name: "help",
        path: "/help",
        title: "Help · Blue Eel",
        description: "How to use Blue Eel, for learners, grown-ups, teachers and experts: getting started, practice, sharing and how to get help.",
        search: Listed,
        words: &[
            ">Help</h1>",
            ">Getting help</h2>",
            ">Using Blue Eel</h2>",
        ],
    }

    /// The start page, which the site serves as `index.html`.
    HOME {
        name: "index",
        path: "/",
        title: "Blue Eel · Learn to write by tracing letters",
        description: "Children learn to write by tracing letters and words on a phone, tablet or computer. Try a letter free, no account; grown-ups can add more.",
        search: Listed,
        words: &[
            ">Blue Eel</h1>",
            ">Writing made simple!</h2>",
            "href=\"/letter\"",
            ">Try a letter</a>",
            "For grown-ups: what an account adds",
            ">Create a free account</a>",
        ],
    }

    /// An invitation's page (sparkhill decision 0008 item 8): opened by a link
    /// someone was sent, never searched for.
    JOIN {
        name: "join",
        path: "/join",
        title: "Invitation · Blue Eel",
        description: "Open an invitation to Blue Eel: see what it asks, what it would share and when it ends, then sign in to accept or decline it.",
        search: KeptOut,
        words: &[
            ">Invitation</h1>",
            ">The code you were given",
            ">Open the invitation</button>",
        ],
    }

    LETTER {
        name: "letter",
        path: "/letter",
        title: "Letter practice · Blue Eel",
        description: "Letter practice: watch each lowercase letter being drawn, then trace it yourself until it comes easily, before moving on to words.",
        search: Listed,
        words: &[
            "Welcome!",
            "Press Start when you are ready to begin.",
            ">Start</button>",
        ],
    }

    LETTERING {
        name: "lettering",
        path: "/lettering",
        title: "Letters · Blue Eel experts",
        description: "For a Blue Eel expert: each letter's shape and strokes at every lettering version, with the notes left on it and the change log.",
        search: KeptOut,
        words: &[
            ">Letters</h1>",
            ">Sign in</button>",
        ],
    }

    /// Where the money goes, which the runway bar links (`health.rs`).
    MONEY {
        name: "money",
        path: "/money",
        title: "Where the money goes · Blue Eel",
        description: "Blue Eel is free and stays free, with no ads. What it costs to run, who pays for it today, and why paying is never needed.",
        search: Listed,
        words: &[
            ">Where the money goes</h1>",
            "Blue Eel is free and stays free.",
            "every jimhillr app",
        ],
    }

    MY_LEARNERS {
        name: "learners",
        path: "/learners",
        title: "My learners · Blue Eel",
        description: "A guardian's learners: add a learner with a nickname and a picture to tap, and invite a second guardian.",
        search: KeptOut,
        words: &[
            ">My learners</h1>",
            ">Sign in</button>",
        ],
    }

    MY_STUDENTS {
        name: "students",
        path: "/students",
        title: "My students · Blue Eel",
        description: "A teacher's home: make programs of letters and words, try them, share them as a practice link, and invite families to share.",
        search: KeptOut,
        words: &[
            ">My students</h1>",
            ">Sign in</button>",
        ],
    }

    /// The wrong-page screen, which every address with no page gets.
    NOT_FOUND {
        name: "404",
        path: "/no-such-page",
        title: "Page not found · Blue Eel",
        description: "This page isn't part of Blue Eel. Go back to the start to practice writing letters, words and capitals by tracing them.",
        search: Unlisted,
        words: &[
            "Sorry, you appear to have turned to the wrong page",
            "(404)",
        ],
    }

    PERSONAS {
        name: "personas",
        path: "/personas",
        title: "Personas · Blue Eel",
        description: "For Blue Eel's admin and testers: see the app as a guardian, a learner, an expert or an educator would, on sample data only.",
        search: KeptOut,
        words: &[
            ">Personas</h1>",
            ">Sign in</button>",
        ],
    }

    PRACTICE_LAB {
        name: "practice-lab",
        path: "/practice-lab",
        title: "Practice lab · Blue Eel experts",
        description: "For a Blue Eel expert: try the tracing check, live feedback, lettering versions and other modes on this device.",
        search: KeptOut,
        words: &[
            ">Practice lab</h1>",
            ">Sign in</button>",
        ],
    }

    PRIVACY {
        name: "privacy",
        path: "/privacy",
        title: "Privacy · Blue Eel",
        description: "What Blue Eel keeps about learners and the adults around them, where it is kept, for how long, and what sharing with an expert sends.",
        search: Listed,
        words: &[
            ">Privacy</h1>",
            "What we keep when you add a learner",
            "Sharing practice with an expert",
            "To ask about your data, press ",
        ],
    }

    QUESTIONS {
        name: "questions",
        path: "/questions",
        title: "Questions · Blue Eel experts",
        description: "For a Blue Eel expert: what Blue Eel asks its domain experts, each with the practice or letters to try, and the answers so far.",
        search: KeptOut,
        words: &[
            ">Questions</h1>",
            ">Sign in</button>",
        ],
    }

    SEND_FEEDBACK {
        name: "send-feedback",
        path: "/send-feedback",
        title: "Send feedback · Blue Eel",
        description: "Tell Blue Eel what works and what doesn't. Nothing is sent until you press Send, and you see exactly what it sends first.",
        search: KeptOut,
        words: &[
            ">Tell Blue Eel what you think</h1>",
            ">Send feedback</h2>",
        ],
    }

    SETTINGS {
        name: "settings",
        path: "/settings",
        title: "Practice settings · Blue Eel",
        description: "Choose who is practicing on this device, which letters or words they practice and the technique, kept on this device only.",
        search: KeptOut,
        words: &[
            ">Practice settings</h1>",
            "name=\"student\"",
        ],
    }

    SETUP_LINKS {
        name: "setup-links",
        path: "/setup-links",
        title: "Setup links · Blue Eel experts",
        description: "For a Blue Eel expert: pick how Blue Eel checks and shows letters, then share a link and QR code that sets it for a learner.",
        search: KeptOut,
        words: &[
            ">Setup links</h1>",
            ">Sign in</button>",
        ],
    }

    SHARED_LEARNERS {
        name: "shared-learners",
        path: "/shared-learners",
        title: "Learners shared with me · Blue Eel",
        description: "For a Blue Eel expert: the practice and drawings that learners' guardians chose to share with you, by learner code.",
        search: KeptOut,
        words: &[
            ">Learners shared with me</h1>",
            ">Sign in</button>",
        ],
    }

    SHARING {
        name: "sharing",
        path: "/sharing",
        title: "Sharing · Blue Eel",
        description: "Share one learner's practice with one of Blue Eel's experts by email, and stop sharing at any time.",
        search: KeptOut,
        words: &[
            ">Sharing</h1>",
            ">Sign in</button>",
        ],
    }

    SIGN_IN {
        name: "sign-in",
        path: "/sign-in",
        title: "Sign in · Blue Eel",
        description: "One sign-in for every grown-up: parents and guardians, educators and Blue Eel's domain experts. Practice needs no account.",
        search: KeptOut,
        words: &[
            ">Sign in</h1>",
            ">Sign in</button>",
        ],
    }

    START_HERE {
        name: "start-here",
        path: "/start-here",
        title: "Start here · Blue Eel experts",
        description: "For a Blue Eel expert: the three things that help Blue Eel most, answering questions, reviewing letters and tracing, and how far you are.",
        search: KeptOut,
        words: &[
            ">Start here</h1>",
            ">Sign in</button>",
        ],
    }

    START_SESSION {
        name: "session",
        path: "/session",
        title: "Start a session · Blue Eel",
        description: "A guardian picks the learner, what to practice, the technique and the length, then hands over a practice-only session.",
        search: KeptOut,
        words: &[
            ">Start a session</h1>",
            ">Sign in</button>",
        ],
    }

    /// The admin's inbox (user feedback phase 6).
    SUPPORT_INBOX {
        name: "support-inbox",
        path: "/support-inbox",
        title: "Support · Blue Eel experts",
        description: "For Blue Eel's admin: what grown-ups asked with Ask for help, the questions waiting first, to answer on their private links.",
        search: KeptOut,
        words: &[
            ">Support</h1>",
            ">Sign in</button>",
        ],
    }

    /// The page the Worker answers every private link, `/support/<id>`, with
    /// (`../blue_eel_manage_worker/src/help_desk.rs`).
    SUPPORT_REQUEST {
        name: "support",
        path: "/support/link",
        title: "Your question · Blue Eel",
        description: "Your question to Blue Eel and every answer, on a private link: read it, reply to it, and keep the link to yourself.",
        search: KeptOut,
        words: &[">Your question to Blue Eel</h1>"],
    }

    TRACINGS {
        name: "tracings",
        path: "/tracings",
        title: "Tracings · Blue Eel experts",
        description: "For a Blue Eel expert: upload labeled tracings that the tracing check is scored against, and see the ones already sent.",
        search: KeptOut,
        words: &[
            ">Tracings</h1>",
            ">Sign in</button>",
        ],
    }

    USAGE {
        name: "usage",
        path: "/usage",
        title: "Usage · Blue Eel experts",
        description: "For Blue Eel's admin: how many people use it each day and each month, as numbers only, and where a signed-in adult's page broke.",
        search: KeptOut,
        words: &[
            ">Usage</h1>",
            ">Sign in</button>",
        ],
    }

    WELCOME {
        name: "welcome",
        path: "/welcome",
        title: "Welcome · Blue Eel",
        description: "One question for a new Blue Eel account: a parent or guardian, a teacher, or a reading or handwriting expert, and what each gets next.",
        search: KeptOut,
        words: &[
            ">What brings you here?</h1>",
            ">Sign in</button>",
        ],
    }

    WORD {
        name: "word",
        path: "/word",
        title: "Word practice · Blue Eel",
        description: "Word practice: trace short words such as hi, have and fun, joining up the letters you have learned, one word at a time.",
        search: Listed,
        words: &[
            "Welcome!",
            ">Start</button>",
        ],
    }

    YOUR_ACCOUNT {
        name: "account",
        path: "/account",
        title: "Your account · Blue Eel",
        description: "Delete your jimhillr account, with 90 days to change your mind, or delete only what Blue Eel keeps about you.",
        search: KeptOut,
        words: &[
            ">Your account</h1>",
            ">Sign in</button>",
        ],
    }
}
