//! Suggesting a title to a partner, who accepts or rejects it (CUED-011,
//! CUED-012).

use auth_sdk_account::product::Store;
use cued_catalog::Transport;
use cued_core::suggestion::{self, Answer, State, SuggestError};
use cued_wire::{Standing, TitleId};
use product_db::{Insert, Op, Select, Update};
use serde::Deserialize;

use super::pairing::Partner;
use super::{App, Fault, column};
use crate::tables::SUGGESTIONS;

/// Titles a person can suggest in a day.
const SUGGESTIONS_A_DAY: u32 = 50;

/// A row of [`SUGGESTIONS`].
#[derive(Deserialize)]
pub(super) struct Suggested {
    pub title: TitleId,
    pub state: State,
    at_ms: u64,
}

/// A state as its column has it.
fn written(state: State) -> &'static str {
    match state {
        State::Waiting => "waiting",
        State::Accepted => "accepted",
        State::Rejected => "rejected",
    }
}

fn refused(error: SuggestError) -> Fault {
    Fault::Refused(
        409,
        match error {
            SuggestError::NotOnYourList => "Add it to your own list first, then suggest it.",
            SuggestError::AlreadyOnTheirs => "Your partner already has that one.",
            SuggestError::StillWaiting => "Your partner hasn't answered that one yet.",
        },
    )
}

impl<S: Store, T: Transport> App<'_, S, T> {
    /// Everything `from` suggested to `to`, the latest first.
    pub(super) async fn suggested(&self, from: &str, to: &str) -> Result<Vec<Suggested>, Fault> {
        let query = Select::all(&SUGGESTIONS)
            .filter("account_id", Op::Eq, from)
            .filter("partner_id", Op::Eq, to);
        let mut rows: Vec<Suggested> = self.store.all(&query).await?;
        rows.sort_by_key(|row| (std::cmp::Reverse(row.at_ms), row.title));
        Ok(rows)
    }

    /// What waits for `account` to answer.
    pub(super) async fn offered(
        &self,
        account: &str,
        partner: &Partner,
    ) -> Result<Vec<TitleId>, Fault> {
        let rows = self.suggested(&partner.id, account).await?;
        let waiting = rows.iter().filter(|row| row.state == State::Waiting);
        Ok(waiting.map(|row| row.title).collect())
    }

    pub(super) async fn suggest(&self, account: &str, id: TitleId) -> Result<(), Fault> {
        let partner = self.need_partner(account).await?;
        let facts = self.facts_of(id).await?;
        let mine = self.standing(&self.side(account).await?, &facts);
        let theirs = self.standing(&self.side(&partner.id).await?, &facts);
        let before = self.suggested(account, &partner.id).await?;
        let before = before.iter().find(|row| row.title == id);
        let state = suggestion::suggest(
            mine == Standing::Listed,
            // Finished counts too: there is nothing left to suggest.
            theirs != Standing::Neither,
            before.map(|row| row.state),
        )
        .map_err(refused)?;
        let words = "You have suggested a lot today. Try again tomorrow.";
        let count = self
            .count(account, "suggest", SUGGESTIONS_A_DAY, words)
            .await?;
        let row = Insert::row(&SUGGESTIONS)
            .value("account_id", account)
            .value("title", id.to_string())
            .value("partner_id", partner.id)
            .value("state", written(state))
            .value("at_ms", column(self.now_ms))
            .or_update(&["partner_id", "state", "at_ms"]);
        Ok(self.store.write(&[count, row.into()]).await?)
    }

    /// Answers the partner's suggestion. Accepting puts it on the list,
    /// unless it is there or finished by now.
    pub(super) async fn answer_suggestion(
        &self,
        account: &str,
        id: TitleId,
        answer: Answer,
    ) -> Result<(), Fault> {
        const NONE: Fault = Fault::Refused(404, "That suggestion is no longer there.");
        const ANSWERED: Fault = Fault::Refused(409, "You have already answered that one.");
        let partner = self.need_partner(account).await?;
        let rows = self.suggested(&partner.id, account).await?;
        let row = rows.iter().find(|row| row.title == id).ok_or(NONE)?;
        let state = suggestion::answer(row.state, answer).map_err(|_| ANSWERED)?;
        let update = Update::rows(&SUGGESTIONS)
            .set("state", written(state))
            .filter("account_id", Op::Eq, partner.id)
            .filter("title", Op::Eq, id.to_string());
        let mut writes = vec![update.into()];
        if state == State::Accepted {
            let facts = self.facts_of(id).await?;
            if self.standing(&self.side(account).await?, &facts) == Standing::Neither {
                writes.push(self.list_row(account, id));
            }
        }
        Ok(self.store.write(&writes).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_reads_back_as_it_was_written() {
        for state in [State::Waiting, State::Accepted, State::Rejected] {
            let read = serde_json::from_value::<State>(written(state).into()).ok();
            assert_eq!(read, Some(state));
        }
    }
}
