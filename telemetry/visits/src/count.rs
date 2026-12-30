//! The server's half: who isn't counted, the UTC day being counted, and
//! the two numbers kept of it when it ends. A product's Durable Object
//! stores [`Today`] and [`Past`] and reads [`traffic`].

use pay_gate::client::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Seconds in a day.
const DAY: u64 = 86_400;
/// Page loads counted in a UTC day, each one row written. Past it the day's
/// numbers stay where they are, so a script can't run up the bill.
pub const LOADS_PER_DAY: u32 = 50_000;
/// How many finished days are kept: over two years, to compare them.
pub const KEEP_DAYS: usize = 800;
/// The days a month's range covers.
pub const MONTH: u64 = 30;

/// The [`Sketch`]'s registers are picked by this many bits of the hash.
const INDEX_BITS: u32 = 11;
const REGISTERS: usize = 1 << INDEX_BITS;
/// A register is one character, this one for 0, so the sketch is stored as
/// a short string.
const ZERO: u8 = b'0';

/// Words in the `User-Agent` of crawlers that run a page's scripts.
const CRAWLERS: [&str; 5] = ["bot", "crawl", "spider", "headless", "lighthouse"];

/// A page that opened: all a page ever says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opened {
    /// Whether it starts a visit, rather than going on with one.
    pub starts: bool,
}

/// Whether the browser asks not to be measured (Do Not Track or Global
/// Privacy Control). `header` looks a request header up by its lowercase
/// name.
#[must_use]
pub fn opted_out(header: impl Fn(&str) -> Option<String>) -> bool {
    ["dnt", "sec-gpc"]
        .iter()
        .any(|name| header(name).is_some_and(|v| v.trim() == "1"))
}

/// Whether the caller says it is a crawler.
#[must_use]
pub fn is_crawler(header: impl Fn(&str) -> Option<String>) -> bool {
    header("user-agent").is_some_and(|agent| {
        let agent = agent.to_ascii_lowercase();
        CRAWLERS.iter().any(|word| agent.contains(word))
    })
}

/// How many different visitors there were (`HyperLogLog`, Flajolet et al.
/// 2007): each register keeps only the longest run of zeros of any hash that
/// fell in it, so visitors can't be listed from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Sketch(String);

impl Default for Sketch {
    fn default() -> Self {
        Self(char::from(ZERO).to_string().repeat(REGISTERS))
    }
}

impl Sketch {
    /// Adds a visitor by hash, and says whether that changed the sketch. It
    /// always does for the first few hundred, and never for one already in.
    fn add(&mut self, hash: u64) -> bool {
        let index = usize::try_from(hash >> (u64::BITS - INDEX_BITS)).unwrap_or(0);
        // The rest of the hash, with a one below it so the run ends.
        let rest = (hash << INDEX_BITS) | (1 << (INDEX_BITS - 1));
        let run = u8::try_from(rest.leading_zeros() + 1).unwrap_or(u8::MAX);
        let mut registers = std::mem::take(&mut self.0).into_bytes();
        // A stored sketch of another size starts over rather than miscounts.
        if registers.len() != REGISTERS || !registers.is_ascii() {
            registers = vec![ZERO; REGISTERS];
        }
        let grew = match registers.get_mut(index) {
            Some(register) if *register < ZERO + run => {
                *register = ZERO + run;
                true
            }
            _ => false,
        };
        self.0 = String::from_utf8(registers).unwrap_or_default();
        grew
    }

    /// About how many different visitors were added.
    #[must_use]
    pub fn count(&self) -> u32 {
        let registers = f64::from(1_u32 << INDEX_BITS);
        let mut empty = 0_u32;
        let mut sum = 0.0;
        for byte in self.0.bytes() {
            let run = byte.saturating_sub(ZERO);
            empty += u32::from(run == 0);
            sum += (-f64::from(run)).exp2();
        }
        let raw = 0.7213 / (1.0 + 1.079 / registers) * registers * registers / sum;
        let count = if empty > 0 && raw <= 2.5 * registers {
            registers * (registers / f64::from(empty)).ln()
        } else {
            raw
        };
        // At most LOADS_PER_DAY were added, so it fits.
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = count.round() as u32;
        count
    }
}

/// The UTC day being counted. Its salt and sketch go when it ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Today {
    /// Days since 1970-01-01, UTC.
    day: u64,
    salt: [u8; 32],
    sketch: Sketch,
    visits: u32,
    loads: u32,
}

/// A finished day: two numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Past {
    day: u64,
    visitors: u32,
    visits: u32,
}

impl Today {
    /// Starts the day of `now` with `salt`, 32 random bytes.
    #[must_use]
    pub fn new(now: u64, salt: [u8; 32]) -> Self {
        Self {
            day: now / DAY,
            salt,
            sketch: Sketch::default(),
            visits: 0,
            loads: 0,
        }
    }

    /// Whether its day is over at `now`.
    #[must_use]
    pub fn over(&self, now: u64) -> bool {
        self.day != now / DAY
    }

    /// Counts a page that opened, and says whether there is anything to
    /// store. A visitor's first page of the day is a visit whatever the page
    /// says: a tab left open overnight and reloaded is one.
    pub fn count(&mut self, opened: Opened, client: &Client, browser: &str) -> bool {
        if self.loads >= LOADS_PER_DAY {
            return false;
        }
        self.loads += 1;
        // The address goes into the hash and nowhere else.
        let digest = Sha256::new()
            .chain_update(self.salt)
            .chain_update(client.limiter_key())
            .chain_update([0])
            .chain_update(browser)
            .finalize();
        let mut hash = [0; 8];
        hash.copy_from_slice(&digest[..8]);
        let first = self.sketch.add(u64::from_be_bytes(hash));
        self.visits += u32::from(opened.starts || first);
        true
    }

    /// What is kept of the day.
    #[must_use]
    pub fn close(&self) -> Past {
        Past {
            day: self.day,
            visitors: self.sketch.count(),
            visits: self.visits,
        }
    }
}

/// Adds a finished day, dropping the oldest past [`KEEP_DAYS`].
pub fn keep(past: &mut Vec<Past>, day: Past) {
    past.push(day);
    let extra = past.len().saturating_sub(KEEP_DAYS);
    past.drain(..extra);
}

/// One day as the admin reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayCount {
    /// Days since 1970-01-01, UTC.
    pub day: u64,
    pub visitors: u32,
    pub visits: u32,
}

impl From<Past> for DayCount {
    fn from(past: Past) -> Self {
        Self {
            day: past.day,
            visitors: past.visitors,
            visits: past.visits,
        }
    }
}

/// The last 30 finished days. The real number of different visitors is
/// between the busiest day's (everyone came that day) and every day's added
/// up (nobody ever came back).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    pub visits: u32,
    pub visitors_at_least: u32,
    pub visitors_at_most: u32,
}

/// The counts, for a product's admin.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Traffic {
    /// So far, or `None` before the day's first page.
    pub today: Option<DayCount>,
    pub last_30_days: Span,
    /// Finished days with a visit, newest first.
    pub days: Vec<DayCount>,
}

/// The counts at `now`.
#[must_use]
pub fn traffic(today: Option<&Today>, past: &[Past], now: u64) -> Traffic {
    let mut past = past.to_vec();
    let (open, over): (Vec<_>, Vec<_>) = today.into_iter().partition(|t| !t.over(now));
    past.extend(over.iter().map(|t| t.close()));
    let since = (now / DAY).saturating_sub(MONTH);
    let mut span = Span::default();
    for day in past.iter().filter(|p| p.day >= since) {
        span.visits += day.visits;
        span.visitors_at_least = span.visitors_at_least.max(day.visitors);
        span.visitors_at_most += day.visitors;
    }
    Traffic {
        today: open.first().map(|t| t.close().into()),
        last_30_days: span,
        days: past.into_iter().rev().map(DayCount::from).collect(),
    }
}

/// Seconds from `now` until the next midnight UTC (at least 1).
#[must_use]
pub fn until_midnight(now: u64) -> u64 {
    DAY - now % DAY
}

#[cfg(test)]
mod tests;
