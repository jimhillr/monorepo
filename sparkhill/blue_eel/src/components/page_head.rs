//! Each page's title and description (WEB-101): the title names the page,
//! then the site, and the description says what the page offers in 70 to
//! 160 characters, so no two pages share either.

use dioxus::document::eval;
use dioxus::prelude::*;

/// A page's `<title>` and `<meta name="description">`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Head {
    pub title: &'static str,
    pub description: &'static str,
}

pub const HOME: Head = Head {
    title: "Blue Eel · Learn to write by tracing letters",
    description: "Children learn to write by tracing letters and words on a phone, tablet or computer. Try a letter free, no account; grown-ups can add more.",
};
pub const LETTER: Head = Head {
    title: "Letter practice · Blue Eel",
    description: "Letter practice: watch each lowercase letter being drawn, then trace it yourself until it comes easily, before moving on to words.",
};
pub const WORD: Head = Head {
    title: "Word practice · Blue Eel",
    description: "Word practice: trace short words such as hi, have and fun, joining up the letters you have learned, one word at a time.",
};
pub const CAPITAL: Head = Head {
    title: "Capital practice · Blue Eel",
    description: "Capital practice: watch each capital letter being drawn and trace it, the last level before you graduate from Blue Eel.",
};
pub const CONGRATULATIONS: Head = Head {
    title: "Congratulations · Blue Eel",
    description: "You have finished every Blue Eel level, from letters to words to capitals. Start over any time to practice writing again.",
};
pub const EXPERTS: Head = Head {
    title: "Experts · Blue Eel",
    description: "Where Blue Eel's domain experts sign in to review the letters at each lettering version, leave feedback and upload tracings.",
};
pub const GROWN_UPS: Head = Head {
    title: "What an account adds · Blue Eel",
    description: "Learners practice free with no account. A free account lets parents keep each learner's place, educators make programs and experts review.",
};
pub const JOIN: Head = Head {
    title: "Invitation · Blue Eel",
    description: "Open an invitation to Blue Eel: see what it asks, what it would share and when it ends, then sign in to accept or decline it.",
};
pub const HELP: Head = Head {
    title: "Help · Blue Eel",
    description: "How to use Blue Eel, for learners, grown-ups, teachers and experts: getting started, practice, sharing and how to get help.",
};
pub const PRIVACY: Head = Head {
    title: "Privacy · Blue Eel",
    description: "What Blue Eel keeps about learners and the adults around them, where it is kept, for how long, and what sharing with an expert sends.",
};
pub const MONEY: Head = Head {
    title: "Where the money goes · Blue Eel",
    description: "Blue Eel is free and stays free, with no ads. What it costs to run, who pays for it today, and why paying is never needed.",
};
pub const SETTINGS: Head = Head {
    title: "Practice settings · Blue Eel",
    description: "Choose who is practicing on this device, which letters or words they practice and the technique, kept on this device only.",
};
pub const SIGN_IN: Head = Head {
    title: "Sign in · Blue Eel",
    description: "One sign-in for every grown-up: parents and guardians, educators and Blue Eel's domain experts. Practice needs no account.",
};
pub const CREATE_ACCOUNT: Head = Head {
    title: "Create a free account · Blue Eel",
    description: "A free account for the grown-ups around a learner: what it adds for parents and guardians, educators and experts. Practice needs none.",
};
pub const WELCOME: Head = Head {
    title: "Welcome · Blue Eel",
    description: "One question for a new Blue Eel account: a parent or guardian, a teacher, or a reading or handwriting expert, and what each gets next.",
};
pub const START_SESSION: Head = Head {
    title: "Start a session · Blue Eel",
    description: "A guardian picks the learner, what to practice, the technique and the length, then hands over a practice-only session.",
};
pub const MY_LEARNERS: Head = Head {
    title: "My learners · Blue Eel",
    description: "A guardian's learners: add a learner with a nickname and a picture to tap, and invite a second guardian.",
};
pub const MY_STUDENTS: Head = Head {
    title: "My students · Blue Eel",
    description: "A teacher's home: make programs of letters and words, try them, share them as a practice link, and invite families to share.",
};
pub const DATA: Head = Head {
    title: "Data · Blue Eel",
    description: "Everything Blue Eel keeps about each learner you look after: see it, save a copy, correct it, pause sessions or delete it.",
};
pub const YOUR_ACCOUNT: Head = Head {
    title: "Your account · Blue Eel",
    description: "Delete your jimhillr account, with 90 days to change your mind, or delete only what Blue Eel keeps about you.",
};
pub const SHARING: Head = Head {
    title: "Sharing · Blue Eel",
    description: "Share one learner's practice with one of Blue Eel's experts by email, and stop sharing at any time.",
};
pub const START_HERE: Head = Head {
    title: "Start here · Blue Eel experts",
    description: "For a Blue Eel expert: the three things that help Blue Eel most, answering questions, reviewing letters and tracing, and how far you are.",
};
pub const QUESTIONS: Head = Head {
    title: "Questions · Blue Eel experts",
    description: "For a Blue Eel expert: what Blue Eel asks its domain experts, each with the practice or letters to try, and the answers so far.",
};
pub const SHARED_LEARNERS: Head = Head {
    title: "Learners shared with me · Blue Eel",
    description: "For a Blue Eel expert: the practice and drawings that learners' guardians chose to share with you, by learner code.",
};
pub const TRACINGS: Head = Head {
    title: "Tracings · Blue Eel experts",
    description: "For a Blue Eel expert: upload labeled tracings that the tracing check is scored against, and see the ones already sent.",
};
pub const FEEDBACK: Head = Head {
    title: "Feedback · Blue Eel experts",
    description: "For a Blue Eel expert: every note the experts left on every letter, by lettering version, with replies and what was done.",
};
pub const LETTERING: Head = Head {
    title: "Letters · Blue Eel experts",
    description: "For a Blue Eel expert: each letter's shape and strokes at every lettering version, with the notes left on it and the change log.",
};
pub const CONTACT_SHEETS: Head = Head {
    title: "Contact sheets · Blue Eel experts",
    description: "For a Blue Eel expert: every letter of one lettering version on a single sheet, to compare side by side or print.",
};
pub const SETUP_LINKS: Head = Head {
    title: "Setup links · Blue Eel experts",
    description: "For a Blue Eel expert: pick how Blue Eel checks and shows letters, then share a link and QR code that sets it for a learner.",
};
pub const FLAGS: Head = Head {
    title: "Flags · Blue Eel experts",
    description: "For Blue Eel's admin: turn a feature on for everyone, for no one, or only for the experts listed, with a reason for each change.",
};
pub const USAGE: Head = Head {
    title: "Usage · Blue Eel experts",
    description: "For Blue Eel's admin: how many people use it each day and each month, as numbers only, and where a signed-in adult's page broke.",
};
pub const PERSONAS: Head = Head {
    title: "Personas · Blue Eel",
    description: "For Blue Eel's admin and testers: see the app as a guardian, a learner, an expert or an educator would, on sample data only.",
};

pub const AGENT_ACCESS: Head = Head {
    title: "Agent access · Blue Eel experts",
    description: "For Blue Eel's admin: let an agent read the experts' notes and answers, without names, for one hour, and end it at any time.",
};
pub const PRACTICE_LAB: Head = Head {
    title: "Practice lab · Blue Eel experts",
    description: "For a Blue Eel expert: try the tracing check, live feedback, lettering versions and other modes on this device.",
};
pub const SEND_FEEDBACK: Head = Head {
    title: "Send feedback · Blue Eel",
    description: "Tell Blue Eel what works and what doesn't. Nothing is sent until you press Send, and you see exactly what it sends first.",
};
pub const ASK_FOR_HELP: Head = Head {
    title: "Ask for help · Blue Eel",
    description: "Ask Blue Eel a question without an email or a name, and read the answer on a private link that only you have.",
};
pub const SUPPORT_REQUEST: Head = Head {
    title: "Your question · Blue Eel",
    description: "Your question to Blue Eel and every answer, on a private link: read it, reply to it, and keep the link to yourself.",
};
pub const ADMIN_INBOX: Head = Head {
    title: "Inbox · Blue Eel experts",
    description: "For Blue Eel's admin: how many support requests, pieces of feedback and requests to be an expert wait, and where to answer them.",
};
pub const SUPPORT_INBOX: Head = Head {
    title: "Support · Blue Eel experts",
    description: "For Blue Eel's admin: what grown-ups asked with Ask for help, the questions waiting first, to answer on their private links.",
};
pub const FEEDBACK_INBOX: Head = Head {
    title: "People's feedback · Blue Eel experts",
    description: "For Blue Eel's admin: everything people sent with Send feedback, newest first, by what it is about and how it went.",
};
pub const NOT_FOUND: Head = Head {
    title: "Page not found · Blue Eel",
    description: "This page isn't part of Blue Eel. Go back to the start to practice writing letters, words and capitals by tracing them.",
};

/// Sets the page's title and description. The description replaces the
/// one in index.html, so the page never has two.
#[component]
pub fn PageHead(head: Head) -> Element {
    use_effect(move || {
        eval(&crate::device::call("page.description", head.description));
    });
    rsx! {
        document::Title { "{head.title}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: &[Head] = &[
        SEND_FEEDBACK,
        ASK_FOR_HELP,
        SUPPORT_REQUEST,
        ADMIN_INBOX,
        SUPPORT_INBOX,
        FEEDBACK_INBOX,
        DATA,
        YOUR_ACCOUNT,
        PERSONAS,
        MY_STUDENTS,
        SHARED_LEARNERS,
        TRACINGS,
        FEEDBACK,
        LETTERING,
        CONTACT_SHEETS,
        SETUP_LINKS,
        PRACTICE_LAB,
        FLAGS,
        USAGE,
        AGENT_ACCESS,
        SETTINGS,
        SIGN_IN,
        CREATE_ACCOUNT,
        WELCOME,
        START_SESSION,
        MY_LEARNERS,
        SHARING,
        HOME,
        LETTER,
        WORD,
        CAPITAL,
        CONGRATULATIONS,
        EXPERTS,
        HELP,
        PRIVACY,
        MONEY,
        JOIN,
        GROWN_UPS,
        NOT_FOUND,
    ];

    #[test]
    fn every_page_has_its_own_title_and_description() {
        for head in ALL {
            assert!(head.title.chars().count() <= 60, "{}", head.title);
            assert!(head.title.contains("Blue Eel"), "{}", head.title);
            let length = head.description.chars().count();
            assert!(
                (70..=160).contains(&length),
                "{length}: {}",
                head.description
            );
        }
        for (i, a) in ALL.iter().enumerate() {
            for b in &ALL[i + 1..] {
                assert_ne!(a.title, b.title);
                assert_ne!(a.description, b.description);
            }
        }
    }

    #[test]
    fn index_html_and_the_manifest_describe_the_app() {
        let index = include_str!("../../index.html");
        assert!(index.contains(&format!("content=\"{}\"", HOME.description)));
        let manifest = include_str!("../../public/assets/manifest.webmanifest");
        assert!(manifest.contains(&format!("\"description\": \"{}\"", HOME.description)));
        let dioxus = include_str!("../../Dioxus.toml");
        assert!(dioxus.contains(&format!("title = \"{}\"", HOME.title)));
    }
}
