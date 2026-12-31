//! Becoming partners through a link, and ending it.

use auth_sdk_account::product::Store;
use cued_catalog::Transport;
use cued_core::Day;
use cued_core::access::may_read;
use cued_core::pairing::{self, Invite, PairingError, Partnered};
use cued_wire::{Invited, Sharing};
use product_db::{Delete, Insert, Op, Select, Update, Value, Write};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::{App, Fault, column};
use crate::tables::{DAILY_USES, INVITES, PARTNERS, SUGGESTIONS, TOGETHER_ONLY, WATCHED};

/// Links a person can make in a day.
const LINKS_A_DAY: u32 = 10;

const DAY_MS: u64 = 24 * 60 * 60 * 1000;

/// The one person who shares with whoever is asking.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct Partner {
    #[serde(rename = "partner_id")]
    pub id: String,
    pub since: Day,
}

#[derive(Deserialize)]
struct InviteRow {
    account_id: String,
    ends_at_ms: u64,
}

#[derive(Deserialize)]
struct UsesRow {
    day: u64,
    uses: u32,
}

fn refused(error: PairingError) -> Fault {
    Fault::Refused(
        409,
        match error {
            PairingError::YouHaveAPartner => {
                "You already share with a partner. End that first to share with someone else."
            }
            PairingError::LinkNoLongerWorks => "This link no longer works. Ask for a new one.",
            PairingError::OwnLink => {
                "This is your own link. Send it to the person you want to share with."
            }
        },
    )
}

fn hash(secret: &str) -> String {
    super::hex(&Sha256::digest(secret.as_bytes()))
}

impl<S: Store, T: Transport> App<'_, S, T> {
    async fn partner_row(&self, account: &str) -> Result<Option<Partner>, Fault> {
        let row = Select::all(&PARTNERS).filter("account_id", Op::Eq, account);
        Ok(self.store.all(&row).await?.into_iter().next())
    }

    /// The person's partner, whose list and records they may read. This is
    /// the only way the Worker comes by another person's account, and the
    /// other's own row has to name `account` too.
    pub(super) async fn partner(&self, account: &str) -> Result<Option<Partner>, Fault> {
        let Some(partner) = self.partner_row(account).await? else {
            return Ok(None);
        };
        let theirs = self.partner_row(&partner.id).await?;
        let theirs = theirs.as_ref().map(|row| row.id.as_str());
        let may = may_read(&account, &partner.id.as_str(), theirs.as_ref());
        Ok(may.then_some(partner))
    }

    /// [`App::partner`], for what only partners do.
    pub(super) async fn need_partner(&self, account: &str) -> Result<Partner, Fault> {
        const ALONE: Fault = Fault::Refused(409, "You have no partner to share that with.");
        self.partner(account).await?.ok_or(ALONE)
    }

    /// `GET /api/partner`.
    pub(super) async fn sharing(&self, account: &str) -> Result<Sharing, Fault> {
        if let Some(partner) = self.partner(account).await? {
            return Ok(Sharing {
                since: Some(partner.since),
                waiting: self.offered(account, &partner).await?.len(),
                invite_ends_ms: None,
            });
        }
        let mine = Select::all(&INVITES).filter("account_id", Op::Eq, account);
        let open = self.open_invite(mine).await?;
        Ok(Sharing {
            invite_ends_ms: open.map(|invite| invite.ends_at_ms),
            ..Sharing::default()
        })
    }

    async fn open_invite(&self, query: Select) -> Result<Option<InviteRow>, Fault> {
        let open = query.filter("ends_at_ms", Op::Gt, column(self.now_ms));
        Ok(self.store.all(&open).await?.into_iter().next())
    }

    /// Makes a link. The one before it, if any, stops working.
    pub(super) async fn invite(&self, account: &str, secret: &str) -> Result<Invited, Fault> {
        let has_partner = self.partner_row(account).await?.is_some();
        let invite = pairing::invite(account, has_partner, self.now()).map_err(refused)?;
        let words = "You have made many links today. Try again tomorrow.";
        let count = self.count(account, "invite", LINKS_A_DAY, words).await?;
        let ends_ms = invite.ends * 1000;
        let row = Insert::row(&INVITES)
            .value("account_id", account)
            .value("secret_hash", hash(secret))
            .value("ends_at_ms", column(ends_ms))
            .or_update(&["secret_hash", "ends_at_ms"]);
        self.store.write(&[count, row.into()]).await?;
        Ok(Invited {
            secret: secret.into(),
            ends_ms,
        })
    }

    pub(super) async fn cancel_invite(&self, account: &str) -> Result<(), Fault> {
        Ok(self.store.write(&[drop_invite(account)]).await?)
    }

    /// Who made the link, if `account` may accept it now.
    async fn maker(&self, account: &str, secret: &str) -> Result<String, Fault> {
        let query = Select::all(&INVITES).filter("secret_hash", Op::Eq, hash(secret));
        let row = self.open_invite(query).await?;
        let maker = match &row {
            Some(row) => self.partner_row(&row.account_id).await?.is_some(),
            None => false,
        };
        let partnered = Partnered {
            maker,
            accepter: self.partner_row(account).await?.is_some(),
        };
        let invite = row.map(|row| Invite {
            maker: row.account_id,
            ends: row.ends_at_ms / 1000,
        });
        let pair = pairing::accept(invite, account.to_owned(), partnered, self.now());
        let pair = pair.map_err(refused)?;
        let maker = pair.partner_of(&account.to_owned()).cloned();
        maker.ok_or(refused(PairingError::LinkNoLongerWorks))
    }

    /// Whether the link would work for `account`, before the page says what
    /// accepting it shares.
    pub(super) async fn check_link(&self, account: &str, secret: &str) -> Result<(), Fault> {
        self.maker(account, secret).await.map(|_| ())
    }

    /// Pairs `account` with whoever made the link.
    pub(super) async fn accept(&self, account: &str, secret: &str) -> Result<(), Fault> {
        let maker = self.maker(account, secret).await?;
        let row = |one: &str, other: &str| -> Write {
            Insert::row(&PARTNERS)
                .value("account_id", one)
                .value("partner_id", other)
                .value("since", super::day_of(self.now_ms).to_string())
                .into()
        };
        let writes = [
            row(account, &maker),
            row(&maker, account),
            drop_invite(account),
            drop_invite(&maker),
        ];
        match self.store.write(&writes).await {
            Ok(()) => Ok(()),
            // Either paired with someone a moment ago, and the table's key
            // refused a second partner: say so, as if it had been first.
            Err(error) => {
                self.maker(account, secret).await?;
                Err(error.into())
            }
        }
    }

    /// Ends sharing for both. Each keeps their own list and records; all
    /// that was between them goes.
    pub(super) async fn end_sharing(&self, account: &str) -> Result<(), Fault> {
        let Some(partner) = self.partner_row(account).await? else {
            return Ok(());
        };
        let mut writes = Vec::new();
        for (one, other) in [(account, partner.id.as_str()), (&partner.id, account)] {
            for table in [&PARTNERS, &SUGGESTIONS, &TOGETHER_ONLY] {
                let theirs = Delete::rows(table)
                    .filter("account_id", Op::Eq, one)
                    .filter("partner_id", Op::Eq, other);
                writes.push(theirs.into());
            }
            let forget = Update::rows(&WATCHED)
                .set("went_ahead", Value::Null)
                .filter("account_id", Op::Eq, one)
                .filter("went_ahead", Op::IsNotNull, Value::Null);
            writes.push(forget.into());
        }
        Ok(self.store.write(&writes).await?)
    }

    /// The write that counts one more `what` today, unless there were
    /// already `most`.
    pub(super) async fn count(
        &self,
        account: &str,
        what: &str,
        most: u32,
        words: &'static str,
    ) -> Result<Write, Fault> {
        let day = self.now_ms / DAY_MS;
        let query = Select::all(&DAILY_USES)
            .filter("account_id", Op::Eq, account)
            .filter("what", Op::Eq, what);
        let rows: Vec<UsesRow> = self.store.all(&query).await?;
        let today = rows.iter().find(|row| row.day == day);
        let uses = today.map_or(0, |row| row.uses);
        if uses >= most {
            return Err(Fault::Refused(429, words));
        }
        Ok(Insert::row(&DAILY_USES)
            .value("account_id", account)
            .value("what", what)
            .value("day", column(day))
            .value("uses", i64::from(uses + 1))
            .or_update(&["day", "uses"])
            .into())
    }
}

fn drop_invite(account: &str) -> Write {
    Delete::rows(&INVITES)
        .filter("account_id", Op::Eq, account)
        .into()
}
