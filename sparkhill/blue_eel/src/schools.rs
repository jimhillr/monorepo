//! Schools in Blue Eel (sparkhill decision 0002 items 6 and 11, decision
//! 0006 item 10; rights phase 6): on My class, an educator acts for a
//! school, adds its classes and learners under the school's consent, gives
//! a family the code that claims their child, hands the tablet to the class
//! (`components/class_pictures.rs`), sees how it is doing, and brings in
//! other teachers (`components/schools.rs`). The API Worker
//! (`../blue_eel_manage_worker/src/schools.rs`) keeps schools and decides
//! who may do what; the page shows only while the admin has the
//! `school_accounts` flag on for the educator ([`open`]).

pub mod wire;

use dioxus::document::eval;
use wire::{Class, Home, SCHOOLS_PATH, School, SchoolsAction, SchoolsPage};

use crate::learner_session::{Answer, call_path_js};
use crate::programs::{UNREADABLE, sentence};

/// The route that answers the caller's own flags
/// (`auth_sdk_authz::flags::api::PATH`).
pub const FLAGS_PATH: &str = "/v1/flags";

/// The flag that opens schools for someone (`../authz/flags.toml`).
pub const SCHOOL_ACCOUNTS: &str = "school_accounts";

/// What the Worker's 403 says to a teacher the flag doesn't open schools
/// for (`SCHOOLS_OFF` in `../blue_eel_manage_worker/src/schools.rs`).
const SCHOOLS_OFF: &str = "school accounts aren't open yet";

/// Why the Worker refused, for the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The sentence to show.
    pub words: String,
    /// Whether what the page shows is out of date (the school notice
    /// changed), so it reads itself again.
    pub stale: bool,
}

/// Whether the learner with ID `learner` is in a class of the teacher
/// with `token`.
pub async fn teaches(token: &str, learner: &str) -> bool {
    let answer = call(SCHOOLS_PATH, token, None).await;
    answer.status == 200 && has_learner(&answer.body, learner)
}

/// Whether a class on the schools page in `body` has the learner with ID
/// `learner`. It reads only the IDs: this runs in the main file when a
/// session is unlocked, and reading the whole [`SchoolsPage`] would keep
/// the school pages' code in every learner's download (SPRK-013).
#[must_use]
pub fn has_learner(body: &str, learner: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(body).is_ok_and(|page| {
        list(&page, "schools")
            .iter()
            .flat_map(learners_at)
            .any(|l| l["id"] == learner)
    })
}

/// The items of `value`'s array `key`; none when it has no such array.
fn list(value: &serde_json::Value, key: &str) -> Vec<serde_json::Value> {
    value[key].as_array().cloned().unwrap_or_default()
}

/// The learners in every class of `school`, a school on the schools page.
fn learners_at(school: &serde_json::Value) -> Vec<serde_json::Value> {
    list(school, "classes")
        .iter()
        .flat_map(|class| list(class, "learners"))
        .collect()
}

/// The IDs of the class learners that go with the account of the teacher
/// with `token`, or `None` when the Worker didn't say.
pub async fn learners_to_clear(token: &str) -> Option<Vec<String>> {
    let answer = call(SCHOOLS_PATH, token, None).await;
    deleted_with_account(answer.status, &answer.body)
}

/// The IDs of the learners that deleting their teacher's account deletes,
/// from the Worker's answer for the schools page: those no guardian
/// claimed, at each school nobody else teaches at. `None` when the answer
/// can't be read. A teacher schools aren't open for has no class to clear.
/// It reads only the IDs, as [`has_learner`] does.
#[must_use]
pub fn deleted_with_account(status: i64, body: &str) -> Option<Vec<String>> {
    let page = serde_json::from_str::<serde_json::Value>(body).ok()?;
    // The words tell it from the 403 an account just deleted gets.
    if status == 403 && page["error"] == SCHOOLS_OFF {
        return Some(Vec::new());
    }
    if status != 200 || !page["schools"].is_array() {
        return None;
    }
    let ids = list(&page, "schools")
        .iter()
        .filter(|school| school["educators"] == 1)
        .flat_map(learners_at)
        .filter(|learner| learner["claimed"] == false)
        .filter_map(|learner| learner["id"].as_str().map(str::to_owned))
        .collect();
    Some(ids)
}

/// Whether schools are open for the adult with `token`. Anything but a
/// clear yes leaves them off, as the Worker does.
pub async fn open(token: &str) -> bool {
    let answer = call(FLAGS_PATH, token, None).await;
    answer.status == 200 && is_on(&answer.body)
}

/// Whether `/v1/flags`' `body` has [`SCHOOL_ACCOUNTS`] on.
#[must_use]
pub fn is_on(body: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(body)
        .is_ok_and(|v| v["flags"][SCHOOL_ACCOUNTS] == "on")
}

/// `GET` (no `action`) or `POST` one to [`SCHOOLS_PATH`] with `token`.
///
/// # Errors
///
/// Why the Worker refused, or that it couldn't be reached.
pub async fn send(token: &str, action: Option<&SchoolsAction>) -> Result<SchoolsPage, Refusal> {
    let body = action.and_then(|a| serde_json::to_string(a).ok());
    let answer = call(SCHOOLS_PATH, token, body.as_deref()).await;
    read(answer.status, &answer.body)
}

async fn call(path: &str, token: &str, body: Option<&str>) -> Answer {
    Answer::parse(
        &eval(&call_path_js(path, token, body))
            .join::<String>()
            .await
            .unwrap_or_default(),
    )
}

/// What the Worker's `status` and `body` mean.
///
/// # Errors
///
/// The refusal to show.
pub fn read(status: i64, body: &str) -> Result<SchoolsPage, Refusal> {
    let words = match status {
        200 => match serde_json::from_str(body) {
            Ok(page) => return Ok(page),
            Err(_) => UNREADABLE.to_owned(),
        },
        401 => "Your sign-in has run out. Sign in again.".to_owned(),
        _ => serde_json::from_str::<serde_json::Value>(body)
            .ok()
            .and_then(|v| v["error"].as_str().map(sentence))
            .unwrap_or_else(|| UNREADABLE.to_owned()),
    };
    Err(Refusal {
        words,
        stale: status == 409,
    })
}

/// The classes of one school year at `school`, in the page's order.
#[must_use]
pub fn in_year<'a>(school: &'a School, year: &str) -> Vec<&'a Class> {
    school.classes.iter().filter(|c| c.year == year).collect()
}

/// The school years `school` has classes in, each once, in the page's
/// order. Empty is the classes made before classes had one.
#[must_use]
pub fn years(school: &School) -> Vec<String> {
    let mut years: Vec<String> = Vec::new();
    for class in &school.classes {
        if !years.contains(&class.year) {
            years.push(class.year.clone());
        }
    }
    years
}

/// `year` as the page names it: "the 2026-27 school year".
#[must_use]
pub fn year_words(year: &str) -> String {
    if year.is_empty() {
        "the classes with no school year".to_owned()
    } else {
        format!("the {year} school year")
    }
}

/// Whether `class` is still on `page`.
#[must_use]
pub fn has_class(page: &SchoolsPage, class: &str) -> bool {
    page.schools
        .iter()
        .flat_map(|s| &s.classes)
        .any(|c| c.id == class)
}

/// What the page says once a school year is deleted, or, when `refused`
/// stopped it, how many of its classes are `left`.
#[must_use]
pub fn year_done(year: &str, left: usize, refused: Option<&str>) -> String {
    match (refused, left) {
        (None, _) => format!("You deleted {}.", year_words(year)),
        (Some(words), 1) => format!("{words} 1 class is still to delete."),
        (Some(words), n) => format!("{words} {n} classes are still to delete."),
    }
}

/// The IDs of the learners `action` deletes from the schools on `page`:
/// those it takes out that no guardian claimed. A claimed one lives on with
/// their guardian, so this tablet keeps their practice.
#[must_use]
pub fn deletes(page: &SchoolsPage, action: &SchoolsAction) -> Vec<String> {
    page.schools
        .iter()
        .flat_map(|s| {
            s.classes
                .iter()
                .flat_map(move |c| c.learners.iter().map(move |l| (s, c, l)))
        })
        .filter(|(school, class, learner)| {
            !learner.claimed
                && match action {
                    SchoolsAction::RemoveLearner { learner: id } => learner.id == *id,
                    SchoolsAction::DeleteClass { class: id } => class.id == *id,
                    SchoolsAction::EndSchool { school: id } => school.id == *id,
                    _ => false,
                }
        })
        .map(|(_, _, learner)| learner.id.clone())
        .collect()
}

/// The list that goes home to each family as plain text, to paste into an
/// email or a letter.
#[must_use]
pub fn home_text(home: &Home) -> String {
    let list = |items: &[String]| -> String { items.iter().map(|i| format!("- {i}\n")).collect() };
    format!(
        "{}\n\n{KEPT}\n{}\n{SEES}\n{}\n{HOW_LONG}\n{}\n\n{NEVER}\n{}",
        home.title,
        list(&home.shares),
        list(&home.who_sees),
        home.kept,
        list(&home.never),
    )
}

/// The headings of the list that goes home, on the page and as text.
pub const KEPT: &str = "What is kept";
pub const SEES: &str = "Who sees it";
pub const HOW_LONG: &str = "For how long";
pub const NEVER: &str = "What is never kept";

/// Where on the page an action's answer shows: the ID of the school or
/// class it is about, or [`TOP`].
#[must_use]
pub fn place(page: &SchoolsPage, action: &SchoolsAction) -> String {
    match action {
        SchoolsAction::AgreeTerms { school, .. }
        | SchoolsAction::AddClass { school, .. }
        | SchoolsAction::InviteEducator { school } => school.clone(),
        SchoolsAction::AddLearner { class, .. }
        | SchoolsAction::PictureCodes { class, .. }
        | SchoolsAction::ClassProgress { class } => class.clone(),
        SchoolsAction::ClaimCode { learner } | SchoolsAction::RemoveLearner { learner } => page
            .schools
            .iter()
            .flat_map(|s| &s.classes)
            .find(|c| c.learners.iter().any(|l| l.id == *learner))
            .map_or_else(|| TOP.to_owned(), |c| c.id.clone()),
        SchoolsAction::DeleteClass { class } => page
            .schools
            .iter()
            .find(|s| s.classes.iter().any(|c| c.id == *class))
            .map_or_else(|| TOP.to_owned(), |s| s.id.clone()),
        SchoolsAction::AddSchool { .. }
        | SchoolsAction::JoinSchool { .. }
        | SchoolsAction::EndSchool { .. }
        | SchoolsAction::LeaveSchool { .. } => TOP.to_owned(),
    }
}

/// The top of the schools on the page, for what is about no one school.
pub const TOP: &str = "schools";

/// What the page says once `action` is done, from the page `before` and
/// `after` it.
#[must_use]
pub fn done(before: &SchoolsPage, action: &SchoolsAction, after: &SchoolsPage) -> String {
    let school = |id: &str| {
        before
            .schools
            .iter()
            .find(|s| s.id == id)
            .map_or("The school", |s| s.name.as_str())
    };
    let learner = |id: &str| {
        before
            .schools
            .iter()
            .flat_map(|s| &s.classes)
            .flat_map(|c| &c.learners)
            .find(|l| l.id == id)
            .map_or("The learner", |l| l.nickname.as_str())
    };
    match action {
        SchoolsAction::AddSchool { name, .. } => {
            format!("{} is added. Now add a class.", name.trim())
        }
        SchoolsAction::AgreeTerms { .. } => {
            "Thank you. You can add learners and start sessions again.".to_owned()
        }
        SchoolsAction::AddClass { name, .. } => {
            format!("{} is added. Now add its learners.", name.trim())
        }
        SchoolsAction::AddLearner { nickname, .. } => format!("{} is added.", nickname.trim()),
        SchoolsAction::ClaimCode { learner: id } => {
            format!("The code for {}'s family is ready.", learner(id))
        }
        SchoolsAction::InviteEducator { .. } => {
            "The code for another teacher is ready, below.".to_owned()
        }
        SchoolsAction::RemoveLearner { learner: id } => {
            format!("{} is out of the class.", learner(id))
        }
        SchoolsAction::DeleteClass { class: id } => {
            let name = before
                .schools
                .iter()
                .flat_map(|s| &s.classes)
                .find(|c| c.id == *id)
                .map_or("The class", |c| c.name.as_str());
            format!("{name} is deleted.")
        }
        SchoolsAction::EndSchool { school: id } => format!("{} has ended.", school(id)),
        SchoolsAction::PictureCodes { on: true, .. } => {
            "Picture codes are on. Each learner's three pictures are beside their name.".to_owned()
        }
        SchoolsAction::PictureCodes { on: false, .. } => {
            "Picture codes are off. A learner taps only their own picture to start.".to_owned()
        }
        SchoolsAction::ClassProgress { .. } => "How the class is doing is below.".to_owned(),
        SchoolsAction::LeaveSchool { school: id } => {
            format!("You no longer act for {}.", school(id))
        }
        SchoolsAction::JoinSchool { .. } => after
            .schools
            .iter()
            .find(|s| !before.schools.iter().any(|b| b.id == s.id))
            .map_or_else(
                || "You already act for that school.".to_owned(),
                |s| format!("You now act for {} too.", s.name),
            ),
    }
}

#[cfg(test)]
mod tests;
