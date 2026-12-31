//! A title one partner suggests to the other, who accepts or rejects it.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Where a suggestion stands. The sender sees it too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Waiting,
    Accepted,
    Rejected,
}

/// The other person's answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Accept,
    Reject,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum SuggestError {
    #[error("only a title on your own list can be suggested")]
    NotOnYourList,
    #[error("your partner already has this title")]
    AlreadyOnTheirs,
    #[error("your partner hasn't answered this one yet")]
    StillWaiting,
}

/// The answer came after the suggestion was already answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("this suggestion was already answered")]
pub struct AlreadyAnswered;

/// Suggests a title. `before` is the last suggestion of the same title to
/// the same person, if any; an answered one may be made again.
///
/// # Errors
///
/// When the title isn't the sender's to suggest, or there is nothing new to
/// ask.
pub fn suggest(
    on_your_list: bool,
    on_their_list: bool,
    before: Option<State>,
) -> Result<State, SuggestError> {
    if !on_your_list {
        Err(SuggestError::NotOnYourList)
    } else if on_their_list {
        Err(SuggestError::AlreadyOnTheirs)
    } else if before == Some(State::Waiting) {
        Err(SuggestError::StillWaiting)
    } else {
        Ok(State::Waiting)
    }
}

/// Answers a suggestion. Only [`State::Accepted`] adds the title to the
/// answerer's list.
///
/// # Errors
///
/// When it was already answered.
pub fn answer(state: State, answer: Answer) -> Result<State, AlreadyAnswered> {
    match (state, answer) {
        (State::Waiting, Answer::Accept) => Ok(State::Accepted),
        (State::Waiting, Answer::Reject) => Ok(State::Rejected),
        (State::Accepted | State::Rejected, _) => Err(AlreadyAnswered),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cued_011_a_suggestion_waits_until_it_is_answered_once() {
        assert_eq!(suggest(true, false, None), Ok(State::Waiting));
        assert_eq!(answer(State::Waiting, Answer::Accept), Ok(State::Accepted));
        assert_eq!(answer(State::Waiting, Answer::Reject), Ok(State::Rejected));
        for done in [State::Accepted, State::Rejected] {
            assert_eq!(answer(done, Answer::Accept), Err(AlreadyAnswered));
            assert_eq!(answer(done, Answer::Reject), Err(AlreadyAnswered));
        }
    }

    #[test]
    fn cued_011_a_rejected_title_can_be_suggested_again() {
        assert_eq!(
            suggest(true, false, Some(State::Rejected)),
            Ok(State::Waiting)
        );
        // Accepted, then taken off their list again.
        assert_eq!(
            suggest(true, false, Some(State::Accepted)),
            Ok(State::Waiting)
        );
    }

    #[test]
    fn cued_011_only_a_new_title_on_your_own_list_can_be_suggested() {
        assert_eq!(
            suggest(false, false, None),
            Err(SuggestError::NotOnYourList)
        );
        assert_eq!(
            suggest(true, true, None),
            Err(SuggestError::AlreadyOnTheirs)
        );
        assert_eq!(
            suggest(true, false, Some(State::Waiting)),
            Err(SuggestError::StillWaiting)
        );
    }
}
