//! The JSON Blue Eel and the API Worker exchange on [`SCHOOLS_PATH`]
//! (sparkhill decision 0002 item 6, decision 0006 item 10): Blue Eel's own
//! copy of `../../blue_eel_manage_worker/src/schools/wire.rs`, so no crate
//! builds another. The tests read the Worker's `tests/schools-wire.json`.

use serde::{Deserialize, Serialize};

use crate::experts::learners::wire::LetterProgress;

/// The route, with an educator's Auth0 token: `GET` their [`SchoolsPage`],
/// `POST` a [`SchoolsAction`], answered with the page as it is after.
pub const SCHOOLS_PATH: &str = "/api/schools";

/// The most schools one educator acts for.
pub const MAX_SCHOOLS: usize = 3;

/// The most classes one school has at once.
pub const MAX_CLASSES: usize = 20;

/// The most learners one class has.
pub const MAX_CLASS_LEARNERS: usize = 40;

/// The most educators who act for one school.
pub const MAX_SCHOOL_EDUCATORS: usize = 10;

/// The longest a class's school year may be, in letters.
pub const MAX_YEAR: usize = 20;

/// The lengths a session may have, in minutes: the Worker's
/// `sessions::wire::LENGTHS`, which a test compares.
pub const SESSION_LENGTHS: [u16; 4] = [15, 30, 45, 60];

/// What an educator asks for. Unknown fields are refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum SchoolsAction {
    /// Add a school they act for, agreeing to the school notice's
    /// `terms` at `notice`, the version they were shown.
    AddSchool { name: String, notice: u32 },
    /// Agree to the school notice again at `notice` for `school`, after
    /// it changed: no learner is added until they do.
    AgreeTerms { school: String, notice: u32 },
    /// Add a class at one of their schools, in the school year `year`
    /// (`2026-27`), which is only a label.
    AddClass {
        school: String,
        name: String,
        year: String,
    },
    /// Delete a class, as [`SchoolsAction::RemoveLearner`] for each
    /// learner. Blue Eel deletes a school year by deleting each of its
    /// classes, so no call has more than one class to delete.
    DeleteClass { class: String },
    /// Add a learner to one of their classes.
    AddLearner {
        class: String,
        nickname: String,
        avatar: String,
    },
    /// Make a code a guardian types to claim one of their learners.
    ClaimCode { learner: String },
    /// Take a learner out of the class: deleted at once, or, if a guardian
    /// claimed them, the school's link ends and the guardian keeps them.
    RemoveLearner { learner: String },
    /// End the school's link: every class ends at once, as
    /// [`SchoolsAction::RemoveLearner`] for each learner.
    EndSchool { school: String },
    /// Make a code another teacher at `school` types to act for it too.
    InviteEducator { school: String },
    /// Act for the school whose educator made `code`, confirming that they
    /// teach there and agreeing to the school notice's `terms` at
    /// `notice`, the version they were shown.
    JoinSchool { code: String, notice: u32 },
    /// Stop acting for `school`, which goes on with its other educators;
    /// its only educator ends it instead.
    LeaveSchool { school: String },
    /// Turn the class's picture codes on or off: with them on, each
    /// learner taps their own three pictures to start (decision 0002 item
    /// 4). Turning them on again makes new ones.
    PictureCodes { class: String, on: bool },
    /// Open the class's progress ([`SchoolsPage::progress`]). A learner a
    /// guardian claimed has it recorded in their history.
    ClassProgress { class: String },
}

/// One learner in a class, as their educator sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassLearner {
    pub id: String,
    pub nickname: String,
    pub avatar: String,
    /// Whether a guardian claimed them.
    pub claimed: bool,
    /// The three pictures they tap to start, in order, while the class has
    /// picture codes on.
    #[serde(default)]
    pub pictures: Vec<String>,
}

/// One class's progress, as its teacher opened it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassProgress {
    pub class: String,
    /// The learners who practiced in a teacher's session, in the class's
    /// order.
    pub learners: Vec<LearnerProgress>,
}

/// How one learner did in their class's sessions: never a drawing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LearnerProgress {
    pub learner: String,
    /// Newest practiced first.
    pub letters: Vec<LetterProgress>,
}

/// One class.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Class {
    pub id: String,
    pub name: String,
    /// The school year its teacher typed; empty for a class made before
    /// classes had one.
    #[serde(default)]
    pub year: String,
    pub learners: Vec<ClassLearner>,
}

/// One school the educator acts for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct School {
    pub id: String,
    pub name: String,
    /// The school notice version agreed to for it.
    pub terms: u32,
    /// How many educators act for it, the caller included.
    #[serde(default)]
    pub educators: u32,
    pub classes: Vec<Class>,
}

/// The plain list sent home (`school-notice.toml`'s `[home]`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Home {
    pub title: String,
    pub shares: Vec<String>,
    pub who_sees: Vec<String>,
    pub kept: String,
    pub never: Vec<String>,
}

/// A claim code just made; shown once, only its SHA-256 is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimCode {
    pub learner: String,
    pub code: String,
    /// Seconds since the Unix epoch.
    pub expires_at: u64,
}

/// An invitation for another teacher just made; shown once, only its
/// SHA-256 is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EducatorInvite {
    pub school: String,
    pub code: String,
    /// Seconds since the Unix epoch.
    pub expires_at: u64,
}

/// What `GET` answers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchoolsPage {
    /// The school notice's version, which [`SchoolsAction::AddSchool`]
    /// must name.
    pub notice: u32,
    /// What the newest version changed, for a school that agreed to an
    /// older one.
    #[serde(default)]
    pub changed: String,
    /// What the educator confirms for each school.
    pub terms: Vec<String>,
    /// What they send home.
    pub home: Home,
    pub schools: Vec<School>,
    /// A claim code made by this call.
    #[serde(default)]
    pub code: Option<ClaimCode>,
    /// An invitation for another teacher made by this call.
    #[serde(default)]
    pub invite: Option<EducatorInvite>,
    /// The progress this call opened.
    #[serde(default)]
    pub progress: Option<ClassProgress>,
}
