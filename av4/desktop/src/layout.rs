//! Where everything sits on the main window, taken from the original's
//! own form: the layout that release 5.12.8 carries inside the program,
//! which is the layout file of v5.8.30 (`Av4_Main.Frm`) made one column
//! wider for two more buttons. docs/legacy/main-window.md lists every
//! number and what changed between the two.
//!
//! Visual Basic measured in twips: 1,440 to the inch, so 15 to a pixel on
//! an ordinary screen. The numbers here are the form's, unchanged. The
//! original put every control inside one stretching panel, so when the
//! window grows each control keeps its share of the width and height;
//! [`Rect::css`] gives that share.

/// Twips in one pixel at the usual 96 dots per inch.
pub const TWIPS_PER_PIXEL: u32 = 15;

/// The inside of the window as designed, in twips (`ClientWidth` and
/// `ClientHeight`): 697 by 347 pixels.
pub const CLIENT: Size = Size {
    width: 10455,
    height: 5205,
};

/// The panel the controls were laid out on, in twips. It fills the window
/// when the program runs, and the controls stretch with it.
pub const PANEL: Size = Size {
    width: 10305,
    height: 5025,
};

/// The font the form and most of its controls use: Arial, 8.25 points.
pub const FONT_POINTS: f32 = 8.25;

/// The font of the "Main Menu" heading, in points.
pub const HEADING_FONT_POINTS: f32 = 15.75;

/// The font of the "Registered To:" strip, in points.
pub const REGISTERED_FONT_POINTS: f32 = 9.75;

/// A width and a height in twips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    /// Across.
    pub width: u32,
    /// Down.
    pub height: u32,
}

impl Size {
    /// The size in pixels.
    #[must_use]
    pub const fn pixels(self) -> (u32, u32) {
        (self.width / TWIPS_PER_PIXEL, self.height / TWIPS_PER_PIXEL)
    }
}

/// A control's place on the panel, in twips from the panel's top left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// From the left edge.
    pub left: u32,
    /// From the top edge.
    pub top: u32,
    /// Across.
    pub width: u32,
    /// Down.
    pub height: u32,
}

impl Rect {
    /// The place as a share of the panel, as CSS: the control stays where
    /// the original had it at the designed size and stretches with the
    /// window as the original's did.
    #[must_use]
    pub fn css(self) -> String {
        format!(
            "left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%;",
            percent(self.left, PANEL.width),
            percent(self.top, PANEL.height),
            percent(self.width, PANEL.width),
            percent(self.height, PANEL.height),
        )
    }

    /// The place in whole pixels at the designed size: left, top, width
    /// and height.
    #[must_use]
    pub const fn pixels(self) -> (u32, u32, u32, u32) {
        (
            self.left / TWIPS_PER_PIXEL,
            self.top / TWIPS_PER_PIXEL,
            self.width / TWIPS_PER_PIXEL,
            self.height / TWIPS_PER_PIXEL,
        )
    }
}

fn percent(part: u32, whole: u32) -> f64 {
    f64::from(part) * 100.0 / f64::from(whole)
}

const fn rect(left: u32, top: u32, width: u32, height: u32) -> Rect {
    Rect {
        left,
        top,
        width,
        height,
    }
}

/// The blue box behind the heading (`Labels(3)`).
pub const HEADING_BOX: Rect = rect(120, 120, 7815, 615);
/// The words "Main Menu" on the blue box (`Labels(0)`).
pub const HEADING: Rect = rect(240, 240, 1575, 375);
/// The Next Campaign button (`cmdCampaignNext`).
pub const NEXT_CAMPAIGN: Rect = rect(8040, 120, 2055, 300);
/// The Previous Campaign button (`cmdCampaignPrev`).
pub const PREVIOUS_CAMPAIGN: Rect = rect(8040, 420, 2055, 300);
/// The pale yellow strip with the date, the time and the open database
/// (`Labels(2)`).
pub const CLOCK: Rect = rect(120, 840, 9975, 855);
/// The link to the company's web site (`HyperLabel1`).
pub const COMPANY_LINK: Rect = rect(120, 3480, 1635, 285);
/// The link to the product files' web site (`HyperLabel2`).
pub const PRODUCTS_LINK: Rect = rect(120, 3840, 2190, 285);
/// The "Compact DB on Exit" tick box (`chkCompress`).
pub const COMPACT_ON_EXIT: Rect = rect(5280, 3600, 1815, 255);
/// The "Backup Options" box (`Frame1`).
pub const BACKUP_OPTIONS: Rect = rect(7320, 3480, 2775, 615);
/// The "Registered To:" strip (`lblRegName`).
pub const REGISTERED_TO: Rect = rect(120, 4200, 7935, 315);
/// The "<== Your Name ?" button beside it (`cmdUserName`).
pub const YOUR_NAME: Rect = rect(8160, 4200, 1935, 315);
/// The status bar along the bottom (`StatusBar1`).
pub const STATUS_BAR: Rect = rect(120, 4560, 9975, 375);

/// What to do about a backup when the program closes: the three choices
/// in the "Backup Options" box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BackupChoice {
    /// No backup on exit (`optBackupNone`).
    #[default]
    None,
    /// Show the Backup window on exit (`optBackupManual`).
    Manual,
    /// Make a backup beside the database on exit, without asking
    /// (`optBackupAuto`).
    Auto,
}

/// One of the three choices as drawn in the "Backup Options" box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackupOption {
    /// Which choice.
    pub choice: BackupChoice,
    /// Its word.
    pub caption: &'static str,
    /// Where it sits inside the box, in twips from the box's top left.
    pub rect: Rect,
    /// Its place in the tab order.
    pub tab_index: u8,
}

/// The three choices, left to right: Auto, Manual, None.
pub const BACKUP_OPTION_LIST: [BackupOption; 3] = [
    BackupOption {
        choice: BackupChoice::Auto,
        caption: "Auto",
        rect: rect(120, 240, 735, 255),
        tab_index: 16,
    },
    BackupOption {
        choice: BackupChoice::Manual,
        caption: "Manual",
        rect: rect(960, 240, 855, 255),
        tab_index: 17,
    },
    BackupOption {
        choice: BackupChoice::None,
        caption: "None",
        rect: rect(1920, 240, 735, 255),
        tab_index: 18,
    },
];

impl Rect {
    /// The place as a share of a box that is not the panel: the choices
    /// inside "Backup Options" are placed within that box.
    #[must_use]
    pub fn css_within(self, outer: Rect) -> String {
        format!(
            "left:{:.3}%;top:{:.3}%;width:{:.3}%;height:{:.3}%;",
            percent(self.left, outer.width),
            percent(self.top, outer.height),
            percent(self.width, outer.width),
            percent(self.height, outer.height),
        )
    }
}

/// The form's colors that are not the system's own, as CSS. Visual Basic
/// wrote them blue-green-red; these are the same colors the usual way
/// round.
pub mod color {
    /// The heading box: `&H00FF0000&`.
    pub const HEADING_BOX: &str = "#0000ff";
    /// The heading's words: `&H00FFFFFF&`.
    pub const HEADING_TEXT: &str = "#ffffff";
    /// The date and time strip: `&H00C0FFFF&`.
    pub const CLOCK: &str = "#ffffc0";
    /// The "Registered To:" strip: `&H00C0E0FF&`.
    pub const REGISTERED_TO: &str = "#ffe0c0";
    /// The "<== Your Name ?" button: `&H0080C0FF&`.
    pub const YOUR_NAME: &str = "#ffc080";
    /// The two links: `&H00FF0000&`.
    pub const LINK: &str = "#0000ff";
}

/// The word the original put wherever a caption said `####`: AV4's
/// selling period.
pub const PERIOD_NAME: &str = "Campaign";

/// The caption of the Next button, before `####` is filled in.
pub const NEXT_CAMPAIGN_CAPTION: &str = "&Next ####";
/// The caption of the Previous button, before `####` is filled in.
pub const PREVIOUS_CAMPAIGN_CAPTION: &str = "&Previous ####";
/// The tip both campaign buttons show.
pub const CAMPAIGN_TIP: &str = "Change Current ####. See Title Bar For Current #### Setting. ";
/// The heading's words.
pub const HEADING_CAPTION: &str = "Main Menu";
/// The caption of the "Backup Options" box.
pub const BACKUP_OPTIONS_CAPTION: &str = "Backup Options";
/// The words of the link to the company's web site.
pub const COMPANY_LINK_CAPTION: &str = "SierraSoft Ltd ";
/// Where the company link goes.
pub const COMPANY_LINK_ADDRESS: &str = "http://www.SierraSoftLtd.com";
/// The words of the link to the product files' web site.
pub const PRODUCTS_LINK_CAPTION: &str = "Product Databases";
/// Where the product files link goes.
pub const PRODUCTS_LINK_ADDRESS: &str = "http://www.AvonDatabases.com";
/// The Compact tick box's caption.
pub const COMPACT_ON_EXIT_CAPTION: &str = "&Compact DB on Exit";
/// The caption of the button beside the registered name.
pub const YOUR_NAME_CAPTION: &str = "<== Your Name ?";

/// Tab order, as the form numbered it (`TabIndex`). The campaign buttons
/// have numbers but are skipped by the Tab key (`TabStop` false).
pub mod tab {
    /// Next Campaign (not a tab stop).
    pub const NEXT_CAMPAIGN: u8 = 1;
    /// Previous Campaign (not a tab stop).
    pub const PREVIOUS_CAMPAIGN: u8 = 2;
    /// Compact DB on Exit.
    pub const COMPACT_ON_EXIT: u8 = 14;
    /// The "<== Your Name ?" button.
    pub const YOUR_NAME: u8 = 20;
    /// The link to the company's web site.
    pub const COMPANY_LINK: u8 = 24;
    /// The link to the product files' web site.
    pub const PRODUCTS_LINK: u8 = 25;
}

/// One of the ten large buttons (`Commands(0)` to `Commands(9)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenButton {
    /// Which screen it opens.
    pub screen: Screen,
    /// The caption, with `&` before the Alt-key letter.
    pub caption: &'static str,
    /// The tip shown when the mouse rests on it.
    pub tip: &'static str,
    /// Where it sits.
    pub rect: Rect,
    /// Its place in the tab order.
    pub tab_index: u8,
}

/// What each large button opens. The numbers are the original's
/// `Commands` indexes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Screen {
    /// Customers, by way of Search (0).
    Customers = 0,
    /// Products (1).
    Products = 1,
    /// Options (2).
    Options = 2,
    /// Reports (3).
    Reports = 3,
    /// Expenses, which opens the Totals screen (4).
    Expenses = 4,
    /// Utilities (5).
    Utilities = 5,
    /// Histories (6).
    Histories = 6,
    /// Exit (7).
    Exit = 7,
    /// Inventory (8).
    Inventory = 8,
    /// Web Submission, the order summary (9).
    WebSubmission = 9,
}

impl Screen {
    /// The screen's name as its button says it.
    #[must_use]
    pub fn name(self) -> String {
        SCREEN_BUTTONS
            .iter()
            .find(|button| button.screen == self)
            .map(|button| plain(button.caption))
            .unwrap_or_default()
    }
}

const BUTTON_WIDTH: u32 = 1875;
const BUTTON_HEIGHT: u32 = 780;
const ROW_1: u32 = 1800;
const ROW_2: u32 = 2640;
const COLUMNS: [u32; 5] = [120, 2160, 4200, 6240, 8280];

const fn button(
    screen: Screen,
    caption: &'static str,
    tip: &'static str,
    column: usize,
    top: u32,
    tab_index: u8,
) -> ScreenButton {
    ScreenButton {
        screen,
        caption,
        tip,
        rect: rect(COLUMNS[column], top, BUTTON_WIDTH, BUTTON_HEIGHT),
        tab_index,
    }
}

/// The ten large buttons in the order they read on the window: left to
/// right along the top row, then the bottom row. That is also their tab
/// order.
pub const SCREEN_BUTTONS: [ScreenButton; 10] = [
    button(
        Screen::Customers,
        "&Customers",
        "Search / Update Customers, Process Orders.",
        0,
        ROW_1,
        4,
    ),
    button(
        Screen::Products,
        "&Products",
        "Maintain Product Information.",
        1,
        ROW_1,
        5,
    ),
    button(
        Screen::Options,
        "&Options",
        "Set Current #### / Year, Set Processing Options.",
        2,
        ROW_1,
        6,
    ),
    button(
        Screen::Inventory,
        "&Inventory",
        "Maintain Inventory.",
        3,
        ROW_1,
        7,
    ),
    button(
        Screen::Reports,
        "&Reports",
        "View / Print Reports.",
        4,
        ROW_1,
        8,
    ),
    button(
        Screen::Expenses,
        "&Expenses",
        "Enter expenses and amounts due on invoice.",
        0,
        ROW_2,
        9,
    ),
    button(
        Screen::Utilities,
        "&Utilities",
        "Misc. Utility Functions.",
        1,
        ROW_2,
        10,
    ),
    button(
        Screen::Histories,
        "&Histories",
        "Search Order History.",
        2,
        ROW_2,
        11,
    ),
    button(
        Screen::WebSubmission,
        "&Web Submission",
        "Order Summary / Web Submission.",
        3,
        ROW_2,
        12,
    ),
    button(
        Screen::Exit,
        "E&xit",
        "Exit Customer Management System, Remember to keep current backups.",
        4,
        ROW_2,
        13,
    ),
];

/// A caption with its `####` filled in, as the original did when a form
/// loaded.
#[must_use]
pub fn filled(caption: &str) -> String {
    caption.replace("####", PERIOD_NAME)
}

/// A caption split around its Alt-key letter: the text before it, the
/// letter, and the text after. A caption with no `&` has no letter.
#[must_use]
pub fn caption_parts(caption: &str) -> (&str, Option<char>, &str) {
    match caption.split_once('&') {
        Some((before, rest)) => {
            let mut letters = rest.chars();
            match letters.next() {
                Some(letter) => (before, Some(letter), letters.as_str()),
                None => (before, None, ""),
            }
        }
        None => (caption, None, ""),
    }
}

/// The caption as plain words, without the `&`.
#[must_use]
pub fn plain(caption: &str) -> String {
    caption.replacen('&', "", 1)
}

/// The Alt-key letter of a caption, in lower case.
#[must_use]
pub fn access_key(caption: &str) -> Option<char> {
    caption_parts(caption).1.map(|c| c.to_ascii_lowercase())
}
