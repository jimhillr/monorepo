//! A transport that answers from `tests/data/` and remembers what it was
//! asked.

use std::cell::RefCell;
use std::rc::Rc;

use cued_catalog::{Catalog, Limit, NoAnswer, Paces, Request, Response, Source, Transport};

pub const NOW: u64 = 1_798_700_000;
pub const CLIENT: &str = "cued-tests";

#[derive(Clone, Default)]
pub struct Recorded {
    sent: Rc<RefCell<Vec<Request>>>,
    /// Has no turn left for this source.
    full: Option<Source>,
    /// Hosts with this in their name answer this status and `Retry-After`.
    refuses: Option<(&'static str, u16, Option<&'static str>)>,
    series: Option<&'static str>,
}

impl Recorded {
    /// Status 0 stands for no answer at all.
    pub fn refusing(host: &'static str, status: u16, retry_after: Option<&'static str>) -> Self {
        Self {
            refuses: Some((host, status, retry_after)),
            ..Self::default()
        }
    }

    pub fn full(source: Source) -> Self {
        Self {
            full: Some(source),
            ..Self::default()
        }
    }

    pub fn with_series(file: &'static str) -> Self {
        Self {
            series: Some(file),
            ..Self::default()
        }
    }
}

/// A catalog and the record of what it sent.
pub struct Tested {
    catalog: Catalog<Recorded>,
    sent: Rc<RefCell<Vec<Request>>>,
}

impl std::ops::Deref for Tested {
    type Target = Catalog<Recorded>;

    fn deref(&self) -> &Self::Target {
        &self.catalog
    }
}

pub fn catalog(transport: Recorded) -> Tested {
    catalog_with(transport, Paces::default())
}

pub fn catalog_with(transport: Recorded, paces: Paces) -> Tested {
    let sent = Rc::clone(&transport.sent);
    let catalog = Catalog::new(transport, CLIENT, paces);
    Tested { catalog, sent }
}

pub fn sent(tested: &Tested) -> Vec<Request> {
    tested.sent.borrow().clone()
}

#[allow(clippy::unused_async_trait_impl)] // A file never waits; the trait is async for fetch.
impl Transport for Recorded {
    async fn turn(&self, source: Source, limit: Limit) -> Result<(), u64> {
        match self.full {
            Some(full) if full == source => Err(limit.seconds),
            _ => Ok(()),
        }
    }

    #[expect(clippy::disallowed_methods, reason = "reads the recorded answers")]
    async fn send(&self, request: Request) -> Result<Response, NoAnswer> {
        let url = request.url.clone();
        self.sent.borrow_mut().push(request);
        if let Some((host, status, retry_after)) = self.refuses
            && url.contains(host)
        {
            return match status {
                0 => Err(NoAnswer("connection refused".into())),
                _ => Ok(Response {
                    status,
                    retry_after: retry_after.map(Into::into),
                    body: "<html>".into(),
                }),
            };
        }
        let nothing = if url.contains("tvmaze") {
            "[]"
        } else {
            r#"{"results":{"bindings":[]}}"#
        };
        let body = match self.file(&url) {
            Some(file) => {
                let path = format!("{}/tests/data/{file}", env!("CARGO_MANIFEST_DIR"));
                std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
            }
            None => nothing.into(),
        };
        Ok(Response {
            status: 200,
            retry_after: None,
            body,
        })
    }
}

impl Recorded {
    /// The file with the answer to this request, if it was read.
    fn file(&self, url: &str) -> Option<String> {
        if let Some(shows) = url.strip_prefix("https://api.tvmaze.com/shows/") {
            return Some(match shows.strip_suffix("/episodes?specials=1") {
                Some(number) => format!("tvmaze-episodes-{number}.json"),
                None => format!("tvmaze-show-{shows}.json"),
            });
        }
        if url.contains("VALUES%20%3Ffilm") {
            let known = url.contains("wd%3AQ151904%20");
            return known.then(|| "wikidata-film-151904.json".into());
        }
        if url.contains("VALUES") {
            return Some(self.series.unwrap_or("wikidata-series.json").into());
        }
        let source = if url.contains("tvmaze") {
            "tvmaze"
        } else {
            "wikidata"
        };
        ["one-piece", "casino-royale", "zootopia"]
            .into_iter()
            .find(|words| url.contains(&words.replace('-', "%20")))
            .map(|words| format!("{source}-search-{words}.json"))
            .filter(|file| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/data")
                    .join(file)
                    .exists()
            })
    }
}
