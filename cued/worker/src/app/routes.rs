//! Which request does what.

use auth_sdk_account::product::Store;
use cued_wire::{Add, Agree, Answered, Link, TitleId, TogetherOnly};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Answer, App, Fault, Sources};

/// A request behind sign-in, already read.
#[derive(Clone, Copy, Debug, Default)]
pub struct Asked<'a> {
    pub method: &'a str,
    pub path: &'a str,
    /// The `q` of a search.
    pub words: Option<&'a str>,
    pub body: &'a str,
    /// A new random secret, for an invite link.
    pub secret: &'a str,
}

const NOT_FOUND: Fault = Fault::Refused(404, "There is nothing here.");

fn read<B: DeserializeOwned>(body: &str) -> Result<B, Fault> {
    serde_json::from_str(body).map_err(|_| Fault::Refused(400, "That can't be read."))
}

fn title(id: &str) -> Result<TitleId, Fault> {
    id.parse()
        .map_err(|_| Fault::Refused(404, "There is no such title."))
}

fn answer(body: &impl Serialize) -> Answer {
    Answer::json(200, body)
}

impl<S: Store, T: Sources> App<'_, S, T> {
    /// Does what `account` asks.
    ///
    /// # Errors
    ///
    /// Why it wasn't done; [`Fault::answer`] is what to send then.
    pub async fn answer(&self, account: &str, asked: Asked<'_>) -> Result<Answer, Fault> {
        self.asker.replace(Some(account.to_owned()));
        let done = Answer::json(200, &serde_json::json!({}));
        let Some(path) = asked.path.strip_prefix("/api/") else {
            return Err(NOT_FOUND);
        };
        Ok(
            match (asked.method, path.split_once('/').unwrap_or((path, ""))) {
                ("GET", ("watchlist", "")) => answer(&self.watchlist(account).await?),
                ("POST", ("watchlist", "")) => {
                    self.need_agreement(account).await?;
                    self.add(account, read::<Add>(asked.body)?.id).await?;
                    done
                }
                ("DELETE", ("watchlist", id)) => {
                    self.remove(account, title(id)?).await?;
                    done
                }
                ("GET", ("search", "")) => answer(
                    &self
                        .search(account, asked.words.unwrap_or_default())
                        .await?,
                ),
                ("GET", ("titles", id)) => answer(&self.title(account, title(id)?).await?),
                ("GET", ("watched", "")) => answer(&self.watched_titles(account).await?),
                ("POST", ("watched", "")) => answer(&self.mark(account, read(asked.body)?).await?),
                (method, ("partner", rest)) => {
                    return self.answer_partner(account, method, rest, asked).await;
                }
                ("GET", ("up-next", "")) => answer(&self.up_next(account).await?),
                ("GET", ("agreement", "")) => answer(&self.agreement(account).await?),
                ("POST", ("agreement", "")) => {
                    self.agree(account, read::<Agree>(asked.body)?).await?;
                    done
                }
                ("GET", ("export", "")) => answer(&self.export(account).await?),
                _ => return Err(NOT_FOUND),
            },
        )
    }

    /// Everything two partners do, under `/api/partner`.
    async fn answer_partner(
        &self,
        account: &str,
        method: &str,
        path: &str,
        asked: Asked<'_>,
    ) -> Result<Answer, Fault> {
        match (method, path) {
            ("GET", "") => return Ok(answer(&self.sharing(account).await?)),
            ("GET", "lists") => return Ok(answer(&self.partner_lists(account).await?)),
            ("POST", "invite") => {
                self.need_agreement(account).await?;
                return Ok(answer(&self.invite(account, asked.secret).await?));
            }
            ("DELETE", "invite") => self.cancel_invite(account).await?,
            ("POST", "invite/check") => {
                self.check_link(account, &read::<Link>(asked.body)?.secret)
                    .await?;
            }
            ("POST", "") => {
                self.need_agreement(account).await?;
                self.accept(account, &read::<Link>(asked.body)?.secret)
                    .await?;
            }
            ("DELETE", "") => self.end_sharing(account).await?,
            ("POST", "suggestions") => {
                self.need_agreement(account).await?;
                self.suggest(account, read::<Add>(asked.body)?.id).await?;
            }
            ("POST", "suggestions/answer") => {
                let Answered { id, answer } = read(asked.body)?;
                self.answer_suggestion(account, id, answer).await?;
            }
            ("POST", "together") => {
                let TogetherOnly { id, on } = read(asked.body)?;
                self.set_together_only(account, id, on).await?;
            }
            _ => return Err(NOT_FOUND),
        }
        Ok(Answer::json(200, &serde_json::json!({})))
    }
}
