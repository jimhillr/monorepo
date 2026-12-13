//! Flag states and how a site's stored states resolve against the flags
//! it declares in code (standards decision 0018, amendment of 2026-12-12).
//!
//! A site declares each flag with a [`Flag`]: its key, a plain
//! description and its code default. The live states sit in the site's
//! Workers KV namespace as one JSON object under [`KV_KEY`], such as
//! `{"sponsor": "preview"}`, read through a [`FlagStore`]. Anything that
//! goes wrong (the store fails, the value isn't JSON, a state isn't one of
//! the three) falls back to the code default, and a key the site never
//! declared is never shown.

use std::collections::BTreeMap;

/// The KV key that holds a site's flag states.
pub const KV_KEY: &str = "flags";

/// How long a Worker reuses the states it read, so KV is read at most
/// once a minute per isolate however busy the site is.
pub const CACHE_TTL_MS: u64 = 60 * 1000;

/// Who sees a flagged part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    /// Nobody: the part is removed for every visitor.
    Off,
    /// Only previewers, the people Cloudflare Access lets in.
    Preview,
    /// Everyone: the feature is released.
    On,
}

impl State {
    /// The state a stored word names: `off`, `preview` or `on`.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word.trim() {
            "off" => Some(Self::Off),
            "preview" => Some(Self::Preview),
            "on" => Some(Self::On),
            _ => None,
        }
    }

    /// The word stored for this state.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Preview => "preview",
            Self::On => "on",
        }
    }

    /// Whether a visitor sees a part with this state; `previewer` says
    /// whether Access let them in.
    #[must_use]
    pub const fn shows(self, previewer: bool) -> bool {
        match self {
            Self::Off => false,
            Self::Preview => previewer,
            Self::On => true,
        }
    }
}

/// A flag a site declares in code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag {
    /// The key in `data-flag="<key>"` and in the stored states.
    pub key: &'static str,
    /// What the flag hides, in plain words, for the page that flips it.
    pub description: &'static str,
    /// The state used until one is stored, and whenever the stored states
    /// can't be read.
    pub default: State,
}

/// The store's answer could not be had (KV failed or timed out).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreError(pub String);

/// Where a site's flag states live: Workers KV today, behind this one
/// trait so another seat (decision 0018's Flagship or flagd) changes one
/// impl and nothing else.
// Workers run each request on one thread, so the future needn't be Send.
#[allow(async_fn_in_trait)]
pub trait FlagStore {
    /// The stored JSON object of states, or `None` when nothing is stored.
    ///
    /// # Errors
    ///
    /// A [`StoreError`] when the store can't be read.
    async fn read(&self) -> Result<Option<String>, StoreError>;
}

/// Every declared flag's state for one request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct States(BTreeMap<&'static str, State>);

impl States {
    /// Each flag at its code default.
    #[must_use]
    pub fn defaults(flags: &[Flag]) -> Self {
        Self(flags.iter().map(|f| (f.key, f.default)).collect())
    }

    /// Resolve what the store answered against the declared `flags`.
    /// A failed read, a missing or malformed value, or a state that isn't
    /// `off`, `preview` or `on` leaves that flag at its code default.
    /// Stored keys no flag declares are ignored.
    #[must_use]
    pub fn resolve(flags: &[Flag], stored: &Result<Option<String>, StoreError>) -> Self {
        let mut states = Self::defaults(flags);
        let Ok(Some(raw)) = stored else {
            return states;
        };
        let Ok(serde_json::Value::Object(map)) = serde_json::from_str(raw) else {
            return states;
        };
        for (key, state) in &mut states.0 {
            if let Some(found) = map
                .get(*key)
                .and_then(serde_json::Value::as_str)
                .and_then(State::parse)
            {
                *state = found;
            }
        }
        states
    }

    /// The state of `key`, if the site declares it.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<State> {
        self.0.get(key).copied()
    }

    /// Whether a visitor sees parts flagged `key`. A key the site doesn't
    /// declare is never shown, so a typo in a page hides the part rather
    /// than releasing it.
    #[must_use]
    pub fn shows(&self, key: &str, previewer: bool) -> bool {
        self.get(key).is_some_and(|s| s.shows(previewer))
    }

    /// Whether any flag is in preview, so the page can differ by visitor.
    #[must_use]
    pub fn any_preview(&self) -> bool {
        self.0.values().any(|s| *s == State::Preview)
    }
}

/// The states a Worker read last and when (ms since the epoch), reused
/// for [`CACHE_TTL_MS`].
#[derive(Debug, Clone, Default)]
pub struct Cache {
    last: Option<(States, u64)>,
}

impl Cache {
    /// The cached states, while they are fresh at `now_ms`.
    #[must_use]
    pub fn fresh(&self, now_ms: u64) -> Option<&States> {
        self.last
            .as_ref()
            .filter(|(_, at)| now_ms.saturating_sub(*at) < CACHE_TTL_MS)
            .map(|(states, _)| states)
    }

    /// Keep `states`, read at `now_ms`.
    pub fn store(&mut self, states: States, now_ms: u64) {
        self.last = Some((states, now_ms));
    }
}

/// The states for a request: from `cache` while fresh, otherwise read from
/// `store` once and cached, failures included, so a broken store is asked
/// at most once a minute too.
pub async fn load<S: FlagStore>(
    store: Option<&S>,
    flags: &[Flag],
    cache: &std::cell::RefCell<Cache>,
    now_ms: u64,
) -> States {
    if let Some(states) = cache.borrow().fresh(now_ms) {
        return states.clone();
    }
    let stored = match store {
        Some(store) => store.read().await,
        None => Err(StoreError("no flag store bound".to_string())),
    };
    let states = States::resolve(flags, &stored);
    cache.borrow_mut().store(states.clone(), now_ms);
    states
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    const FLAGS: &[Flag] = &[
        Flag {
            key: "sponsor",
            description: "Sponsor buttons",
            default: State::Preview,
        },
        Flag {
            key: "news",
            description: "News",
            default: State::Off,
        },
    ];

    #[allow(clippy::unnecessary_wraps, reason = "the shape a store answers with")]
    fn ok(raw: &str) -> Result<Option<String>, StoreError> {
        Ok(Some(raw.to_string()))
    }

    #[test]
    fn each_state_shows_to_the_right_visitors() {
        assert!(!State::Off.shows(false));
        assert!(!State::Off.shows(true));
        assert!(!State::Preview.shows(false));
        assert!(State::Preview.shows(true));
        assert!(State::On.shows(false));
        assert!(State::On.shows(true));
    }

    #[test]
    fn states_parse_and_print_round_trip() {
        for state in [State::Off, State::Preview, State::On] {
            assert_eq!(State::parse(state.as_str()), Some(state));
        }
        assert_eq!(State::parse(" on "), Some(State::On));
        assert_eq!(State::parse("ON"), None);
        assert_eq!(State::parse("yes"), None);
    }

    #[test]
    fn stored_states_override_defaults() {
        let states = States::resolve(FLAGS, &ok(r#"{"sponsor":"on","news":"preview"}"#));
        assert_eq!(states.get("sponsor"), Some(State::On));
        assert_eq!(states.get("news"), Some(State::Preview));
    }

    #[test]
    fn a_store_failure_falls_back_to_code_defaults() {
        let failed = Err(StoreError("KV down".to_string()));
        assert_eq!(States::resolve(FLAGS, &failed), States::defaults(FLAGS));
        assert_eq!(States::resolve(FLAGS, &Ok(None)), States::defaults(FLAGS));
    }

    #[test]
    fn bad_values_fall_back_per_flag() {
        for raw in ["not json", "[]", "\"on\"", "{}"] {
            assert_eq!(States::resolve(FLAGS, &ok(raw)), States::defaults(FLAGS));
        }
        let states = States::resolve(FLAGS, &ok(r#"{"sponsor":"yes","news":"on"}"#));
        assert_eq!(states.get("sponsor"), Some(State::Preview));
        assert_eq!(states.get("news"), Some(State::On));
        let states = States::resolve(FLAGS, &ok(r#"{"sponsor":1}"#));
        assert_eq!(states.get("sponsor"), Some(State::Preview));
    }

    #[test]
    fn undeclared_keys_are_never_shown() {
        let states = States::resolve(FLAGS, &ok(r#"{"secret":"on"}"#));
        assert_eq!(states.get("secret"), None);
        assert!(!states.shows("secret", true));
        assert!(!states.shows("secret", false));
    }

    #[test]
    fn any_preview_says_when_pages_differ_by_visitor() {
        assert!(States::defaults(FLAGS).any_preview());
        assert!(!States::resolve(FLAGS, &ok(r#"{"sponsor":"on"}"#)).any_preview());
    }

    #[test]
    fn cache_is_fresh_for_a_minute() {
        let mut cache = Cache::default();
        assert!(cache.fresh(0).is_none());
        cache.store(States::defaults(FLAGS), 1_000);
        assert!(cache.fresh(1_000).is_some());
        assert!(cache.fresh(1_000 + CACHE_TTL_MS - 1).is_some());
        assert!(cache.fresh(1_000 + CACHE_TTL_MS).is_none());
        // A clock that goes backwards doesn't make the entry stale.
        assert!(cache.fresh(0).is_some());
    }

    struct Counting {
        answer: Result<Option<String>, StoreError>,
        reads: Cell<u32>,
    }

    #[allow(
        clippy::unused_async,
        reason = "the trait is async; this store never waits"
    )]
    impl FlagStore for Counting {
        async fn read(&self) -> Result<Option<String>, StoreError> {
            self.reads.set(self.reads.get() + 1);
            self.answer.clone()
        }
    }

    /// Run a future that never waits, without an async runtime.
    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        let mut future = std::pin::pin!(future);
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        match future.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(out) => out,
            std::task::Poll::Pending => panic!("the test store never waits"),
        }
    }

    #[test]
    fn load_reads_the_store_once_a_minute() {
        let store = Counting {
            answer: ok(r#"{"sponsor":"on"}"#),
            reads: Cell::new(0),
        };
        let cache = RefCell::new(Cache::default());
        let first = block_on(load(Some(&store), FLAGS, &cache, 0));
        let second = block_on(load(Some(&store), FLAGS, &cache, CACHE_TTL_MS - 1));
        assert_eq!(first.get("sponsor"), Some(State::On));
        assert_eq!(first, second);
        assert_eq!(store.reads.get(), 1);
        block_on(load(Some(&store), FLAGS, &cache, CACHE_TTL_MS));
        assert_eq!(store.reads.get(), 2);
    }

    #[test]
    fn load_fails_closed_to_defaults_and_caches_the_failure() {
        let store = Counting {
            answer: Err(StoreError("KV down".to_string())),
            reads: Cell::new(0),
        };
        let cache = RefCell::new(Cache::default());
        let states = block_on(load(Some(&store), FLAGS, &cache, 0));
        assert_eq!(states, States::defaults(FLAGS));
        block_on(load(Some(&store), FLAGS, &cache, 10));
        assert_eq!(store.reads.get(), 1);
    }

    #[test]
    fn load_without_a_store_uses_defaults() {
        let cache = RefCell::new(Cache::default());
        let states = block_on(load::<Counting>(None, FLAGS, &cache, 0));
        assert_eq!(states, States::defaults(FLAGS));
    }
}
