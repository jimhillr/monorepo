//! The jimhillr icon set: original line icons in the look of the public
//! jimhillr site, in place of emoji, Unicode symbols and dated icon fonts
//! (Jim, 2026-12-12: "Can we create our own iconography in design system
//! based on our www aesthetic?").
//!
//! Every icon is drawn on the same 24-unit grid with a 1.75-unit stroke in
//! `currentColor`, round caps and joins and no fill, so it takes the color
//! of the text around it. Some add one detail in the theme's accent (the
//! coral of the jimhillr sunrise) through the `ds-icon-accent` class. The
//! rules are in `design_system/docs/icons.md`.
//!
//! ```
//! use design_system_icons::{IconName, svg};
//!
//! // Decorative, beside a text label: hidden from screen readers.
//! let menu = svg(IconName::Menu, None);
//! // On its own, as the only content of a button: named.
//! let close = svg(IconName::Close, Some("Close the menu"));
//! assert!(close.contains(r#"aria-label="Close the menu""#));
//! # let _ = menu;
//! ```
//!
//! The crate has no dependencies, so static sites built in Rust use it as
//! well as Dioxus apps (`design_system_dioxus::Icon`).

mod glyphs;

use glyphs::{actions, animals, appearance, kitchen, navigation, people, status};

/// The grid every icon is drawn on, in units.
pub const GRID: u8 = 24;
/// The stroke width every icon is drawn with; `--ds-icon-stroke` overrides it.
pub const STROKE: &str = "1.75";

macro_rules! icons {
    ($($variant:ident => $name:literal, $label:literal, $body:expr;)*) => {
        /// One icon in the set.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum IconName {
            $(
                #[doc = $label]
                $variant,
            )*
        }

        impl IconName {
            /// Every icon, in the order the preview shows them.
            pub const ALL: &'static [IconName] = &[$(IconName::$variant),*];

            /// The icon's kebab-case name, as in `docs/icons.md` and file names.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self { $(IconName::$variant => $name),* }
            }

            /// What the picture shows, in plain words. Not an accessible
            /// name: name an icon by what it does where it is used.
            #[must_use]
            pub const fn label(self) -> &'static str {
                match self { $(IconName::$variant => $label),* }
            }

            /// The icon's shapes, without the `<svg>` around them.
            #[must_use]
            pub const fn body(self) -> &'static str {
                match self { $(IconName::$variant => $body),* }
            }
        }
    };
}

icons! {
    // Moving around.
    Menu => "menu", "Three lines, the last one short", navigation::MENU;
    More => "more", "Three dots in a column", navigation::MORE;
    Close => "close", "A cross", navigation::CLOSE;
    ArrowLeft => "arrow-left", "An arrow pointing left", navigation::ARROW_LEFT;
    ArrowRight => "arrow-right", "An arrow pointing right", navigation::ARROW_RIGHT;
    ChevronLeft => "chevron-left", "A chevron pointing left", navigation::CHEVRON_LEFT;
    ChevronRight => "chevron-right", "A chevron pointing right", navigation::CHEVRON_RIGHT;
    ChevronUp => "chevron-up", "A chevron pointing up", navigation::CHEVRON_UP;
    ChevronDown => "chevron-down", "A chevron pointing down", navigation::CHEVRON_DOWN;
    Home => "home", "A house with an arched door", navigation::HOME;
    ExternalLink => "external-link", "An arrow leaving a box", navigation::EXTERNAL_LINK;
    // Doing things.
    Check => "check", "A check mark", actions::CHECK;
    Plus => "plus", "A plus sign", actions::PLUS;
    Minus => "minus", "A minus sign", actions::MINUS;
    Search => "search", "A magnifying glass", actions::SEARCH;
    Settings => "settings", "Two sliders", actions::SETTINGS;
    Edit => "edit", "A pencil", actions::EDIT;
    Trash => "trash", "A waste bin", actions::TRASH;
    Refresh => "refresh", "A circular arrow", actions::REFRESH;
    Download => "download", "An arrow down onto a line", actions::DOWNLOAD;
    SignIn => "sign-in", "An arrow into a doorway", actions::SIGN_IN;
    SignOut => "sign-out", "An arrow out of a doorway", actions::SIGN_OUT;
    Star => "star", "A star's outline", actions::STAR;
    StarFilled => "star-filled", "A filled star", actions::STAR_FILLED;
    // People.
    Account => "account", "A person's head and shoulders", people::ACCOUNT;
    AccountSignedIn => "account-signed-in", "A person with a check badge", people::ACCOUNT_SIGNED_IN;
    Heart => "heart", "A heart", people::HEART;
    // State.
    Info => "info", "The letter i in a circle", status::INFO;
    Help => "help", "A question mark in a circle", status::HELP;
    Warning => "warning", "An exclamation mark in a triangle", status::WARNING;
    Success => "success", "A check mark in a circle", status::SUCCESS;
    Error => "error", "A cross in a circle", status::ERROR;
    Spinner => "spinner", "A turning arc", status::SPINNER;
    Lock => "lock", "A padlock", status::LOCK;
    Eye => "eye", "An eye", status::EYE;
    // Appearance.
    Sun => "sun", "A sun", appearance::SUN;
    Moon => "moon", "A crescent moon and a star", appearance::MOON;
    Contrast => "contrast", "A half-filled circle", appearance::CONTRAST;
    Language => "language", "A globe", appearance::LANGUAGE;
    Jimhillr => "jimhillr", "The sun rising over the hill", appearance::JIMHILLR;
    // Kitchen and planning.
    Calendar => "calendar", "A calendar page with one day marked", kitchen::CALENDAR;
    Timer => "timer", "A stopwatch", kitchen::TIMER;
    Flame => "flame", "A flame", kitchen::FLAME;
    Servings => "servings", "A plate between a fork and a knife", kitchen::SERVINGS;
    Pot => "pot", "A cooking pot with a lid", kitchen::POT;
    // Animals: Blue Eel's learner pictures.
    Eel => "eel", "An eel peeking out of the sea floor", animals::EEL;
    Otter => "otter", "An otter's face with whiskers", animals::OTTER;
    Owl => "owl", "An owl with ear tufts", animals::OWL;
    Fox => "fox", "A fox's face", animals::FOX;
    Turtle => "turtle", "A turtle walking", animals::TURTLE;
    Bee => "bee", "A bee with two wings", animals::BEE;
    Cat => "cat", "A cat's face with whiskers", animals::CAT;
    Dog => "dog", "A dog's face with floppy ears", animals::DOG;
    Frog => "frog", "A frog's face", animals::FROG;
    Whale => "whale", "A whale with a spout", animals::WHALE;
}

impl IconName {
    /// The icon with this kebab-case name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<IconName> {
        IconName::ALL.iter().copied().find(|i| i.name() == name)
    }
}

/// The attributes every icon's `<svg>` carries, so it draws the same with or
/// without the design system's stylesheet. The stylesheet's `.ds-icon` rules
/// win over them, which is how themes restyle icons.
pub const SVG_ATTRS: [(&str, &str); 8] = [
    ("viewBox", "0 0 24 24"),
    ("width", "24"),
    ("height", "24"),
    ("fill", "none"),
    ("stroke", "currentColor"),
    ("stroke-width", STROKE),
    ("stroke-linecap", "round"),
    ("stroke-linejoin", "round"),
];

/// The whole `<svg>` for `icon`. With a `label` it is an image with that
/// accessible name; without one it is decorative and hidden from assistive
/// technology, for an icon beside words that already say what it means.
#[must_use]
pub fn svg(icon: IconName, label: Option<&str>) -> String {
    let attrs: String = SVG_ATTRS
        .iter()
        .map(|(k, v)| format!(" {k}=\"{v}\""))
        .collect();
    let a11y = match label {
        Some(label) => format!(" role=\"img\" aria-label=\"{}\"", escape(label)),
        None => " aria-hidden=\"true\" focusable=\"false\"".to_string(),
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" class=\"ds-icon ds-icon-{}\"{attrs}{a11y}>{}</svg>",
        icon.name(),
        icon.body()
    )
}

/// Escapes text for an attribute value.
fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests;
