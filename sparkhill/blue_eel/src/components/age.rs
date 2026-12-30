//! How old someone is, asked before Blue Eel lets them have an account
//! (sparkhill decision 0006 item 2, amended 2026-12-30). Jim: "Can we
//! instead ask for age at sign up? And just deny sign up if they are under
//! age?"
//!
//! The question is the neutral one, the year they were born, with no hint
//! which answer passes. **Create a free account** asks it before Auth0's
//! sign-up form opens. An account made anywhere else (another jimhillr
//! app, or Auth0's own Sign up link) is asked it when it first comes here:
//! on the welcome page, or in Set up your family, Set up your class or Ask
//! to join, whichever it opens first ([`AgeFirst`], [`BirthYear`]).
//!
//! Someone too young is turned away ([`TurnedAway`]) here, on the device:
//! nothing is sent, and only when the day is up is kept, never the year
//! ([`TURNED_AWAY_KEY`]), so going back and picking another year doesn't
//! work the same day. An answer that passes is used once more, when they
//! take on a role, where the API Worker checks it again
//! (`check::is_adult` in `../../blue_eel_manage_worker/src/guardians`) and
//! keeps nothing about one it refuses. Until then it is in memory, and in
//! this tab's storage while Auth0's form is open ([`YEAR_KEY`]).

use crate::Route;
use crate::components::learner_data::date;
use crate::components::learner_session::{SessionState, now};
use crate::device;
use dioxus::document::eval;
use dioxus::prelude::*;

/// `localStorage` key for when someone turned away may be asked again, in
/// seconds since the Unix epoch.
pub const TURNED_AWAY_KEY: &str = "blueeel.age_asked_again_at";

/// `sessionStorage` key that carries the year over Auth0's sign-up form.
/// The next load takes it out.
pub const YEAR_KEY: &str = "blueeel.birth_year";

/// How long someone turned away isn't asked again: a day.
pub const TURNED_AWAY_SECONDS: u64 = 86_400;

/// What the question says to an answer that isn't four digits.
pub const FOUR_DIGITS: &str = "Type the year as four digits.";
/// What it says to a year nobody using Blue Eel was born in.
pub const CHECK_THE_YEAR: &str = "Check the year.";

/// What someone answered, for this page load.
#[derive(Clone, Copy)]
pub struct Age {
    /// The year they gave, if it passed.
    born: Signal<Option<u16>>,
    turned_away: Signal<bool>,
    /// The page **Create a free account** was opened from, for a new
    /// account to come back to.
    back: Signal<Option<String>>,
}

impl Default for Age {
    fn default() -> Self {
        Age {
            born: Signal::new(None),
            turned_away: Signal::new(false),
            back: Signal::new(None),
        }
    }
}

impl Age {
    /// Someone who gave `year`, which passed.
    #[cfg(test)]
    pub fn born_in(year: u16) -> Self {
        Age {
            born: Signal::new(Some(year)),
            ..Age::default()
        }
    }

    /// Reads what the last load left: the year someone gave before they
    /// left for the sign-up form, and whether this device turned someone
    /// away in the last day.
    pub async fn load(mut self) {
        let year = read(&device::tab_take(YEAR_KEY)).await;
        if let Ok(year) = year.parse() {
            self.born.set(Some(year));
        }
        let until = read(&device::local_get(TURNED_AWAY_KEY)).await;
        if until.is_empty() {
            return;
        }
        if still(&until, now().await) {
            self.turned_away.set(true);
        } else {
            let _ = eval(&device::local_remove(TURNED_AWAY_KEY));
        }
    }

    /// Whether their answer passed.
    #[must_use]
    pub fn passed(self) -> bool {
        (self.born)().is_some()
    }

    /// Whether they were too young, and aren't asked again today.
    #[must_use]
    pub fn turned_away(self) -> bool {
        (self.turned_away)() && !self.passed()
    }

    /// The year to send from what was `typed`: none for an adult already
    /// `confirmed` in another role, and the one they gave if they were
    /// asked before.
    ///
    /// # Errors
    ///
    /// What to tell someone who has to type it again, or `None` for
    /// someone too young: [`TurnedAway`] then takes the question's place.
    pub async fn answer(
        mut self,
        confirmed: bool,
        typed: &str,
    ) -> Result<Option<u16>, Option<&'static str>> {
        if confirmed {
            return Ok(None);
        }
        if let Some(year) = (self.born)() {
            return Ok(Some(year));
        }
        let now = now().await;
        let this_year = this_year(now);
        let year = year(typed, this_year).map_err(Some)?;
        if old_enough(year, this_year) {
            self.born.set(Some(year));
            return Ok(Some(year));
        }
        let until = (now + TURNED_AWAY_SECONDS).to_string();
        let _ = eval(&device::local_set(TURNED_AWAY_KEY, &until))
            .join::<String>()
            .await;
        self.turned_away.set(true);
        Err(None)
    }

    /// Has a new account come back to `page`.
    pub fn come_back_to(mut self, page: &str) {
        self.back.set(Some(page.to_owned()));
    }

    /// The page a new account comes back to.
    #[must_use]
    pub fn back(self) -> String {
        (self.back)().unwrap_or_else(|| "/".to_owned())
    }
}

async fn read(call: &str) -> String {
    eval(call).join::<String>().await.unwrap_or_default()
}

/// Whether `until`, as kept, is still ahead of `now`, by no more than the
/// day it was set for: a clock put right since can't make it longer.
fn still(until: &str, now: u64) -> bool {
    until
        .parse()
        .is_ok_and(|until: u64| until > now && until <= now + TURNED_AWAY_SECONDS)
}

/// The app's one [`Age`] (`main.rs`), or the page's own where a test draws
/// a page alone.
#[must_use]
pub fn use_age() -> Age {
    use_hook(|| try_consume_context::<Age>().unwrap_or_default())
}

/// The latest year the question takes: this year by the device's clock at
/// `now`, or the year this was written if the clock is behind it.
#[must_use]
pub fn this_year(now: u64) -> u16 {
    let year = date(now).get(..4).and_then(|y| y.parse().ok());
    year.unwrap_or(0).max(2026)
}

/// The year in what was `typed`: any from 1900 to `this_year`.
///
/// # Errors
///
/// What to tell someone who typed anything else.
pub fn year(typed: &str, this_year: u16) -> Result<u16, &'static str> {
    let typed = typed.trim();
    if typed.len() != 4 || !typed.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FOUR_DIGITS);
    }
    let year: u16 = typed.parse().map_err(|_| FOUR_DIGITS)?;
    if (1900..=this_year).contains(&year) {
        Ok(year)
    } else {
        Err(CHECK_THE_YEAR)
    }
}

/// Whether someone born in `year` is 18 whatever their birthday, as the
/// Worker decides it: someone who turns 18 this year may still be 17.
#[must_use]
pub fn old_enough(year: u16, this_year: u16) -> bool {
    this_year.saturating_sub(year) >= 19
}

/// The question's one field, or a line in its place for someone who
/// already answered. Its words say to check the year, whatever it is, and
/// never hint which one passes.
#[component]
pub fn BirthYear(year: Signal<String>, wrong: Option<&'static str>) -> Element {
    if use_age().passed() {
        return rsx! {
            p { class: "eel-plain", "You already said what year you were born, so there is nothing to fill in here." }
        };
    }
    rsx! {
        label { class: "eel-field",
            "What year were you born?"
            input {
                r#type: "text",
                name: "birth-year",
                inputmode: "numeric",
                autocomplete: "off",
                maxlength: 4,
                class: "eel-input",
                value: "{year}",
                oninput: move |e| year.set(e.value()),
            }
        }
        if let Some(words) = wrong {
            p { role: "alert", class: "eel-failed", "{words}" }
        }
        p { class: "eel-note", "Check it before you continue: you can't change it afterwards. We use it once and never keep it." }
    }
}

/// The question as a form of its own, with `button`: `on_pass` hears the
/// year once an answer passes.
#[component]
pub fn AskAge(button: String, on_pass: EventHandler<u16>) -> Element {
    let age = use_age();
    let typed = use_signal(String::new);
    let mut wrong = use_signal(|| None::<&'static str>);
    rsx! {
        form {
            class: "ask-age eel-stack eel-gap-12",
            onsubmit: move |e: FormEvent| {
                e.prevent_default();
                spawn(async move {
                    match age.answer(false, &typed()).await {
                        Ok(year) => {
                            wrong.set(None);
                            if let Some(year) = year {
                                on_pass.call(year);
                            }
                        }
                        Err(words) => wrong.set(words),
                    }
                });
            },
            BirthYear { year: typed, wrong: wrong() }
            button { r#type: "submit", class: "eel-button eel-button-4", "{button}" }
        }
    }
}

/// `children` for an account that holds a role or whose holder already
/// answered; the question first for any other, and [`TurnedAway`] for
/// someone too young.
#[component]
pub fn AgeFirst(children: Element) -> Element {
    let age = use_age();
    let holds_a_role = try_use_context::<SessionState>().is_some_and(|state| {
        let account = state.account.read();
        account.as_ref().is_some_and(|a| !a.roles.is_empty())
    });
    if holds_a_role || age.passed() {
        return children;
    }
    rsx! {
        if age.turned_away() {
            TurnedAway {}
        } else {
            p { class: "eel-plain", "First, one question." }
            AskAge { button: "Continue", on_pass: |_| {} }
        }
    }
}

/// What someone too young reads, in place of the question. The same words
/// whatever year they gave, and none about their age. Someone who already
/// has an account is told how to delete it.
#[component]
pub fn TurnedAway() -> Element {
    let signed_in = try_use_context::<SessionState>().is_some_and(|s| (s.account)().is_some());
    rsx! {
        div { class: "turned-away eel-card eel-stack eel-gap-12", role: "status",
            p { class: "eel-strong", "We can't set up an account for you." }
            p { class: "eel-plain",
                "You can still practice for free, with no account. Blue Eel didn't keep your answer."
            }
            if signed_in {
                p { class: "eel-plain",
                    "The jimhillr account you signed in with is still there. You can delete it on "
                    Link { to: Route::YourAccount {}, class: "text-link", "Your account" }
                    "."
                }
            }
            Link { to: Route::Home {}, class: "eel-button eel-button-4", "Go practice" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mistyped_year_is_caught_before_it_counts() {
        for typed in ["", "84", "19845", "19x4", "+198", "last"] {
            assert_eq!(year(typed, 2026), Err(FOUR_DIGITS), "{typed}");
        }
        for typed in ["0084", "1899", "2027", "2084"] {
            assert_eq!(year(typed, 2026), Err(CHECK_THE_YEAR), "{typed}");
        }
        for born in 1900..=2026 {
            assert_eq!(year(&format!(" {born} "), 2026), Ok(born));
        }
    }

    #[test]
    fn only_someone_18_whatever_their_birthday_is_old_enough() {
        assert!(old_enough(2007, 2026));
        // They turn 18 this year, so they may be 17.
        assert!(!old_enough(2008, 2026));
        assert!(!old_enough(2026, 2026));
    }

    #[test]
    fn this_year_follows_the_device_unless_its_clock_is_behind() {
        assert_eq!(this_year(1_830_297_600), 2028);
        assert_eq!(this_year(0), 2026);
    }

    #[test]
    fn a_no_lasts_a_day_and_never_longer() {
        let now = 1_800_000_000;
        let until = (now + TURNED_AWAY_SECONDS).to_string();
        assert!(still(&until, now));
        assert!(still(&until, now + TURNED_AWAY_SECONDS - 1));
        assert!(!still(&until, now + TURNED_AWAY_SECONDS));
        // The device's clock was a year ahead when it was kept.
        assert!(!still(&until, now - 31_536_000));
        assert!(!still("soon", now));
    }
}
