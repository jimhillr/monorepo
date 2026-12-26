//! What can be pressed in release 5.12.8: each window's buttons, tabs
//! and menu entries, by the caption the original shows.
//!
//! This is the list the click part of a plan is drawn from. It comes
//! from `docs/legacy/menus-5-12-8.md` and `docs/legacy/main-window.md`,
//! which were read from the program's own window descriptions. Version 6
//! shows the same captions, so one plan names the same thing in both.
//!
//! `####` stands where the program writes the representative's word for
//! a campaign, and `&` comes before the underlined letter, as in the
//! original.

/// What kind of thing a target is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A push button.
    Button,
    /// A menu entry; its caption is the path, `&File > &New Database`.
    Menu,
    /// A tab of a tabbed box.
    Tab,
    /// A tick box.
    Tick,
    /// One choice of a group where only one can be chosen.
    Choice,
}

/// Whether the suite presses a target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Care {
    /// Pressed, many times, in a random order.
    Pressed,
    /// Never pressed by the click part, for the reason given.
    Left(&'static str),
}

/// One thing a person can press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    /// What it is.
    pub kind: Kind,
    /// Its caption in the original.
    pub caption: &'static str,
    /// Whether the suite presses it.
    pub care: Care,
}

/// One window of the program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Screen {
    /// The suite's name for the window.
    pub name: &'static str,
    /// The main window button that opens it; empty for the main window.
    pub opened_by: &'static str,
    /// Everything on it that can be pressed.
    pub targets: &'static [Target],
}

const PAPER: Care = Care::Left("prints on paper");
const WEB: Care = Care::Left("opens a web site");
const FILE: Care = Care::Left("changes which database is open; the plan's own steps do this");
const SHUT: Care = Care::Left("closes the window; the plan closes it at the end of a visit");
const HELP: Care = Care::Left("starts the Windows help viewer, a separate program");
const KEY: Care = Care::Left("registration has its own to-do");
const OTHER: Care = Care::Left("opens another window; the plan visits each window on its own");

const fn button(caption: &'static str) -> Target {
    Target {
        kind: Kind::Button,
        caption,
        care: Care::Pressed,
    }
}
const fn menu(caption: &'static str) -> Target {
    Target {
        kind: Kind::Menu,
        caption,
        care: Care::Pressed,
    }
}
const fn tab(caption: &'static str) -> Target {
    Target {
        kind: Kind::Tab,
        caption,
        care: Care::Pressed,
    }
}
const fn left(kind: Kind, caption: &'static str, care: Care) -> Target {
    Target {
        kind,
        caption,
        care,
    }
}

/// The grid and window-size entries every window's Misc menu has.
macro_rules! misc {
    ($($extra:expr),* $(,)?) => {
        &[
            $($extra,)*
            left(Kind::Menu, "&Misc > &Print Screen", PAPER),
            menu("&Misc > &Save Grid Layout"),
            menu("&Misc > &Reset Grid Layout"),
            menu("&Misc > &Reset Screen Size / Position"),
            left(Kind::Menu, "&Help > &Help", HELP),
            menu("&Help > &About"),
            left(Kind::Menu, "&Help > &Order This Software", WEB),
        ]
    };
}

/// Every window the suite knows, the main window first.
pub const SCREENS: &[Screen] = &[
    Screen {
        name: "Main",
        opened_by: "",
        targets: &[
            button("&Next ####"),
            button("&Previous ####"),
            left(Kind::Button, "&Customers", OTHER),
            left(Kind::Button, "&Products", OTHER),
            left(Kind::Button, "&Options", OTHER),
            left(Kind::Button, "&Inventory", OTHER),
            left(Kind::Button, "&Reports", OTHER),
            left(Kind::Button, "&Expenses", OTHER),
            left(Kind::Button, "&Utilities", OTHER),
            left(Kind::Button, "&Histories", OTHER),
            left(Kind::Button, "&Web Submission", OTHER),
            left(Kind::Button, "E&xit", SHUT),
            left(Kind::Button, "SierraSoft Ltd", WEB),
            left(Kind::Button, "Product Databases", WEB),
            Target {
                kind: Kind::Tick,
                caption: "Compact DB on Exit",
                care: Care::Pressed,
            },
            Target {
                kind: Kind::Choice,
                caption: "Auto",
                care: Care::Pressed,
            },
            Target {
                kind: Kind::Choice,
                caption: "Manual",
                care: Care::Pressed,
            },
            Target {
                kind: Kind::Choice,
                caption: "None",
                care: Care::Pressed,
            },
            button("<== Your Name ?"),
            left(Kind::Menu, "&File > &New Database", FILE),
            left(Kind::Menu, "&File > &Open Existing Database", FILE),
            left(Kind::Menu, "&File > &Close Database", FILE),
            menu("&File > &Backup Database"),
            menu("&File > &Restore Backup"),
            menu("&File > &Repair Database"),
            menu("&File > &Compact Database"),
            left(Kind::Menu, "&File > E&xit", SHUT),
            menu("&File > &Import Product Database"),
            left(Kind::Menu, "&Misc > &Print Screen", PAPER),
            menu("&Misc > &Reset Screen Size / Positon"), // spellchecker:disable-line
            menu("&Misc > &Reset All Screens Sizes / Positions"),
            menu("&Misc > &Reset All Grids"),
            left(Kind::Menu, "&Help > &Help", HELP),
            menu("&Help > &About"),
            left(Kind::Menu, "&Help > &Order This Software", WEB),
            left(Kind::Menu, "&Register > Enter Registration Code", KEY),
        ],
    },
    Screen {
        name: "Customers",
        opened_by: "&Customers",
        targets: misc![
            menu("&Misc > Save Payment Grid Layout"),
            menu("&Misc > Reset Payment Grid Layout"),
            menu("&Misc > Save Dates Grid Layout"),
            menu("&Misc > Reset Dates Grid Layout"),
            button("Apply Previous Balance"),
            button("Clear & Pay In Full"),
            button("Pay Another #### In Full"),
            button("Payment Details"),
            button("No Picture"),
            left(
                Kind::Button,
                "Select Customer Picture",
                Care::Left("asks for a picture file")
            ),
            left(Kind::Button, "Yahoo Maps", WEB),
            left(Kind::Button, "Google Maps", WEB),
            left(Kind::Button, "Mapquest", WEB),
        ],
    },
    Screen {
        name: "Products",
        opened_by: "&Products",
        targets: misc![
            menu("&Data Entry > &Show Current ####"),
            menu("&Data Entry > &Show BaseLine ####"),
            menu("&Data Entry > &Data Entry Current ####"),
            menu("&Data Entry > &Data Entry BaseLine ####"),
            menu("&Filter > &By #### Year"),
            menu("&Filter > &By #### Number"),
            menu("&Filter > &By Product Number"),
            menu("&Filter > &By Earnings Level"),
            menu("&Filter > &By Page"),
            menu("&Filter > &By Description"),
            menu("&Filter > &By Shade Fragrance"),
            menu("&Filter > &By Size"),
            menu("&Filter > &By Notes"),
            menu("&Filter > &By Tax 1"),
            menu("&Filter > &By Tax 2"),
            menu("&Filter > &By Unit Price"),
            menu("&Filter > &By Special Price"),
            menu("&Filter > &By Regular Price"),
            menu("&Filter > &By #### Year and Number"),
            menu("&Misc > &Copy Products To Next ####"),
        ],
    },
    Screen {
        name: "Options",
        opened_by: "&Options",
        targets: misc![
            tab("General"),
            tab("Printing (1)"),
            tab("Printing (2)"),
            tab("Invoice Messages"),
            tab("Taxes"),
            tab("Global Messages"),
            tab("Report Email"),
            tab("Language"),
            menu("&Misc > Save Earnings Grid Layout"),
            menu("&Misc > Reset Earnings Grid Layout"),
        ],
    },
    Screen {
        name: "Inventory",
        opened_by: "&Inventory",
        targets: misc![
            left(Kind::Menu, "&File > E&xit", SHUT),
            left(Kind::Menu, "&Misc > &Print Inventory Report", PAPER),
            menu("&Misc > &Print Preview Inventory Report"),
            menu("&Filter > &In Stock"),
            menu("&Filter > &Sold"),
            menu("&Filter > &By Product"),
            menu("&Filter > &Clear Filter"),
        ],
    },
    Screen {
        name: "Reports",
        opened_by: "&Reports",
        targets: misc![tab("&1. Payments"), tab("&2. Balances")],
    },
    Screen {
        name: "Expenses",
        opened_by: "&Expenses",
        targets: misc![],
    },
    Screen {
        name: "Utilities",
        opened_by: "&Utilities",
        targets: misc![
            tab("&1. Existing Payments"),
            tab("&2. Orders Without Payments"),
            menu("&Misc > Save Payments Tab-1 Grid Layout"),
            menu("&Misc > Reset Payments Tab-1 Grid Layout"),
            menu("&Misc > Save Payments Tab-2 Grid Layout"),
            menu("&Misc > Reset Payments Tab-2 Grid Layout"),
        ],
    },
    Screen {
        name: "Histories",
        opened_by: "&Histories",
        targets: misc![],
    },
    Screen {
        name: "Web Submission",
        opened_by: "&Web Submission",
        targets: &[
            left(Kind::Menu, "&File > &Print", PAPER),
            menu("&File > &View"),
            left(Kind::Menu, "&File > E&xit", SHUT),
            left(Kind::Menu, "&Misc > &Print Screen", PAPER),
            menu("&Misc > &Reset all Options / Check Boxes to defaults"),
            menu("&Misc > &Reset Screen Size / Position"),
            left(Kind::Menu, "&Help > &Help", HELP),
        ],
    },
];

/// The window with this name.
#[must_use]
pub fn screen(name: &str) -> Option<&'static Screen> {
    SCREENS.iter().find(|screen| screen.name == name)
}

impl Screen {
    /// The targets the click part presses.
    pub fn pressed(&self) -> impl Iterator<Item = &'static Target> {
        self.targets
            .iter()
            .filter(|target| target.care == Care::Pressed)
    }
}

/// A caption as the program shows it once the representative's word for
/// a campaign is in place.
#[must_use]
pub fn shown(caption: &str, campaign_word: &str) -> String {
    caption.replace("####", campaign_word)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{Care, SCREENS, screen, shown};

    #[test]
    fn every_window_but_main_is_opened_by_a_main_window_button() {
        let main = screen("Main").map(|main| main.targets).unwrap_or_default();
        for other in SCREENS.iter().filter(|screen| screen.name != "Main") {
            assert!(
                main.iter().any(|target| target.caption == other.opened_by),
                "{} has no button on the main window",
                other.name
            );
        }
    }

    #[test]
    fn no_window_lists_a_caption_twice() {
        for screen in SCREENS {
            let mut seen = BTreeSet::new();
            for target in screen.targets {
                assert!(
                    seen.insert(target.caption),
                    "{}: {} twice",
                    screen.name,
                    target.caption
                );
            }
        }
    }

    #[test]
    fn nothing_that_prints_or_opens_a_web_site_is_pressed() {
        for screen in SCREENS {
            for target in screen.pressed() {
                let caption = target.caption;
                let preview = caption.contains("Preview");
                assert!(
                    preview || !caption.contains("&Print"),
                    "{}: {caption} would print on paper",
                    screen.name
                );
                assert!(!caption.contains("Maps") && !caption.contains("Order This Software"));
            }
        }
    }

    #[test]
    fn every_left_out_target_says_why() {
        for target in SCREENS.iter().flat_map(|screen| screen.targets) {
            if let Care::Left(why) = target.care {
                assert!(!why.is_empty());
            }
        }
    }

    #[test]
    fn the_campaign_word_goes_where_the_marks_are() {
        assert_eq!(shown("&Next ####", "Campaign"), "&Next Campaign");
    }
}
