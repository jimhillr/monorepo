//! Which request does what.

use auth_sdk_account::product::Store;
use cued_catalog::Transport;
use cued_wire::{Add, TitleId};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::{Answer, App, Fault};

/// A request behind sign-in, already read.
#[derive(Clone, Copy, Debug, Default)]
pub struct Asked<'a> {
    pub method: &'a str,
    pub path: &'a str,
    /// The `q` of a search.
    pub words: Option<&'a str>,
    pub body: &'a str,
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

impl<S: Store, T: Transport> App<'_, S, T> {
    /// Does what `account` asks.
    ///
    /// # Errors
    ///
    /// Why it wasn't done; [`Fault::answer`] is what to send then.
    pub async fn answer(&self, account: &str, asked: Asked<'_>) -> Result<Answer, Fault> {
        let done = Answer::json(200, &serde_json::json!({}));
        let Some(path) = asked.path.strip_prefix("/api/") else {
            return Err(NOT_FOUND);
        };
        Ok(
            match (asked.method, path.split_once('/').unwrap_or((path, ""))) {
                ("GET", ("watchlist", "")) => answer(&self.watchlist(account).await?),
                ("POST", ("watchlist", "")) => {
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
                ("POST", ("watched", "")) => {
                    self.mark(account, read(asked.body)?).await?;
                    done
                }
                ("GET", ("up-next", "")) => answer(&self.up_next(account).await?),
                _ => return Err(NOT_FOUND),
            },
        )
    }
}
