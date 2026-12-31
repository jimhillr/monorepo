//! What a person sees of their partner's list and records (CUED-009,
//! CUED-010).

use auth_sdk_account::product::Store;
use cued_catalog::Transport;
use cued_core::suggestion::State;
use cued_wire::{PartnerLists, Sent, Standing, TheirTitle, TitleId, WithPartner};

use super::list::Side;
use super::titles::Facts;
use super::together::between;
use super::{App, Fault};

impl<S: Store, T: Transport> App<'_, S, T> {
    /// `GET /api/partner/lists`.
    pub(super) async fn partner_lists(&self, account: &str) -> Result<PartnerLists, Fault> {
        let partner = self.need_partner(account).await?;
        let mine = self.side(account).await?;
        let theirs = self.side(&partner.id).await?;
        let marked = self.together_only(account, Some(&partner)).await?;
        let offered = self.offered(account, &partner).await?;
        let sent = self.suggested(account, &partner.id).await?;

        let mut history: Vec<_> = theirs.records.last.iter().collect();
        history.sort_by_key(|(title, last)| (std::cmp::Reverse(**last), **title));
        let every = theirs.added.iter().chain(theirs.records.last.keys());
        let every = every
            .chain(&offered)
            .chain(sent.iter().map(|row| &row.title));
        let facts = self.facts(every.copied()).await?;

        let title = |id: &TitleId| {
            let facts = facts.get(id)?;
            Some(TheirTitle {
                card: facts.card(),
                progress: self.progress_of(facts, &theirs.records.watched),
                on: theirs.records.last.get(id).map(|(on, _)| *on),
                yours: self.standing(&mine, facts),
                together: between(*id, &marked, &mine, &theirs),
            })
        };
        let left = theirs.added.iter().filter(|id| {
            let facts = facts.get(id);
            facts.is_some_and(|facts| self.standing(&theirs, facts) == Standing::Listed)
        });
        let card = |id: &TitleId| facts.get(id).map(Facts::card);
        Ok(PartnerLists {
            offered: offered.iter().filter_map(card).collect(),
            sent: sent
                .iter()
                .filter_map(|row| {
                    let state = row.state;
                    card(&row.title).map(|card| Sent { card, state })
                })
                .collect(),
            watchlist: left.filter_map(title).collect(),
            watched: history.iter().filter_map(|(id, _)| title(id)).collect(),
        })
    }

    /// The partner's half of a title's page.
    pub(super) async fn with_partner(
        &self,
        account: &str,
        mine: &Side,
        facts: &Facts,
    ) -> Result<Option<WithPartner>, Fault> {
        let Some(partner) = self.partner(account).await? else {
            return Ok(None);
        };
        let id = facts.id();
        let theirs = self.side(&partner.id).await?;
        let marked = self.together_only(account, Some(&partner)).await?;
        let sent = self.suggested(account, &partner.id).await?;
        let came = self.suggested(&partner.id, account).await?;
        let state = |rows: &[super::suggest::Suggested]| {
            let row = rows.iter().find(|row| row.title == id);
            row.map(|row| row.state)
        };
        Ok(Some(WithPartner {
            theirs: self.standing(&theirs, facts),
            progress: self.progress_of(facts, &theirs.records.watched),
            together: between(id, &marked, mine, &theirs),
            sent: state(&sent),
            offered: state(&came) == Some(State::Waiting),
        }))
    }
}
