//! The write budgets (glossary: "Write budgets", forge decision 0001 point
//! 6): at most `writes_per_hour` writes an hour and `prs_per_day` new MRs a
//! UTC day per account on each host, and a full stop on any rate-limit
//! response. The numbers come from `[budgets]` in `standards/reviewers.toml`.
//!
//! This is the local guard: a JSON file in the user's state folder, shared
//! by every `chores` run on this machine. Secret management's `chores creds stop`
//! carries a stop to every session.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

const HOUR: u64 = 3600;
const DAY: u64 = 86_400;
/// How long a stop lasts when the host gives no reset time.
const DEFAULT_STOP: u64 = HOUR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub writes_per_hour: usize,
    pub prs_per_day: usize,
}

impl Limits {
    pub fn load(root: &Path) -> Result<Self> {
        #[derive(Deserialize)]
        struct File {
            budgets: Budgets,
        }
        #[derive(Deserialize)]
        struct Budgets {
            writes_per_hour: usize,
            prs_per_day: usize,
        }
        let path = root.join("standards/reviewers.toml");
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let file: File =
            toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        Ok(Self {
            writes_per_hour: file.budgets.writes_per_hour,
            prs_per_day: file.budgets.prs_per_day,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Write,
    NewMr,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Entry {
    host: String,
    account: String,
    at: u64,
    kind: Kind,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Stop {
    host: String,
    until: u64,
    why: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Ledger {
    #[serde(default)]
    writes: Vec<Entry>,
    #[serde(default)]
    stops: Vec<Stop>,
}

pub struct Budget {
    path: PathBuf,
    limits: Limits,
    account: String,
}

/// Where the ledger lives: `$JIMHILLR_FORGE_STATE`, else
/// `$XDG_STATE_HOME/jimhillr/forge-budget.json`, else `~/.local/state/...`.
pub fn default_path() -> PathBuf {
    if let Some(p) = std::env::var_os("JIMHILLR_FORGE_STATE") {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("XDG_STATE_HOME").map_or_else(
        || {
            PathBuf::from(std::env::var_os("HOME").unwrap_or_else(|| "/tmp".into()))
                .join(".local/state")
        },
        PathBuf::from,
    );
    base.join("jimhillr/forge-budget.json")
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

impl Budget {
    pub fn new(path: PathBuf, limits: Limits, account: &str) -> Self {
        Self {
            path,
            limits,
            account: account.to_string(),
        }
    }

    fn load(&self) -> Result<Ledger> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => serde_json::from_str(&text)
                .with_context(|| format!("parsing {}", self.path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Ledger::default()),
            Err(e) => Err(e).with_context(|| format!("reading {}", self.path.display())),
        }
    }

    fn save(&self, ledger: &Ledger) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_vec_pretty(ledger)?)?;
        std::fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    /// Fails when a stop holds for `host`, or the write would go over budget.
    /// Records the write when it fits.
    pub fn spend(&self, host: &str, kind: Kind, at: u64) -> Result<()> {
        let mut ledger = self.load()?;
        ledger.writes.retain(|e| e.at + DAY > at);
        ledger.stops.retain(|s| s.until > at);
        if let Some(stop) = ledger.stops.iter().find(|s| s.host == host) {
            bail!(
                "writes to {host} are stopped for {} more minutes after a rate-limit response ({}); \
                 stop and tell Jim rather than retrying",
                (stop.until - at).div_ceil(60),
                stop.why
            );
        }
        let mine = |e: &&Entry| e.host == host && e.account == self.account;
        let hour = ledger
            .writes
            .iter()
            .filter(mine)
            .filter(|e| e.at + HOUR > at)
            .count();
        if hour >= self.limits.writes_per_hour {
            bail!(
                "{} has made {hour} writes to {host} in the last hour, the budget is {}; wait",
                self.account,
                self.limits.writes_per_hour
            );
        }
        if kind == Kind::NewMr {
            let today = ledger
                .writes
                .iter()
                .filter(mine)
                .filter(|e| e.kind == Kind::NewMr && e.at / DAY == at / DAY)
                .count();
            if today >= self.limits.prs_per_day {
                bail!(
                    "{} has opened {today} MRs on {host} today (UTC), the budget is {}; open it tomorrow",
                    self.account,
                    self.limits.prs_per_day
                );
            }
        }
        ledger.writes.push(Entry {
            host: host.to_string(),
            account: self.account.clone(),
            at,
            kind,
        });
        self.save(&ledger)
    }

    /// Stops every write to `host` until `until` (or an hour from `at`).
    pub fn stop(&self, host: &str, at: u64, until: Option<u64>, why: &str) -> Result<()> {
        let mut ledger = self.load()?;
        ledger.stops.retain(|s| s.host != host);
        ledger.stops.push(Stop {
            host: host.to_string(),
            until: until.unwrap_or(at + DEFAULT_STOP).max(at + 60),
            why: why.to_string(),
        });
        self.save(&ledger)
    }

    /// Writes left this hour and MRs left today, for `status` output.
    pub fn left(&self, host: &str, at: u64) -> Result<(usize, usize)> {
        let ledger = self.load()?;
        let mine: Vec<_> = ledger
            .writes
            .iter()
            .filter(|e| e.host == host && e.account == self.account)
            .collect();
        let hour = mine.iter().filter(|e| e.at + HOUR > at).count();
        let today = mine
            .iter()
            .filter(|e| e.kind == Kind::NewMr && e.at / DAY == at / DAY)
            .count();
        Ok((
            self.limits.writes_per_hour.saturating_sub(hour),
            self.limits.prs_per_day.saturating_sub(today),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn budget(dir: &tempfile::TempDir, writes: usize, prs: usize) -> Budget {
        Budget::new(
            dir.path().join("b.json"),
            Limits {
                writes_per_hour: writes,
                prs_per_day: prs,
            },
            "jimhillr-agt",
        )
    }

    #[test]
    fn holds_writes_to_the_hourly_budget() {
        let dir = tempfile::tempdir().unwrap();
        let b = budget(&dir, 2, 10);
        let t = 1_000_000;
        b.spend("gitlab.com", Kind::Write, t).unwrap();
        b.spend("gitlab.com", Kind::Write, t + 1).unwrap();
        assert!(b.spend("gitlab.com", Kind::Write, t + 2).is_err());
        // Another host has its own budget.
        b.spend("github.com", Kind::Write, t + 2).unwrap();
        // An hour later the first writes have aged out.
        b.spend("gitlab.com", Kind::Write, t + HOUR + 1).unwrap();
        assert_eq!(b.left("gitlab.com", t + HOUR + 1).unwrap().0, 1);
    }

    #[test]
    fn holds_new_mrs_to_the_daily_budget() {
        let dir = tempfile::tempdir().unwrap();
        let b = budget(&dir, 100, 1);
        let t = 10 * DAY + 10;
        b.spend("gitlab.com", Kind::NewMr, t).unwrap();
        let err = b
            .spend("gitlab.com", Kind::NewMr, t + 2 * HOUR)
            .unwrap_err();
        assert!(err.to_string().contains("today"), "{err}");
        b.spend("gitlab.com", Kind::NewMr, 11 * DAY).unwrap();
    }

    #[test]
    fn a_stop_blocks_every_write_until_it_ends() {
        let dir = tempfile::tempdir().unwrap();
        let b = budget(&dir, 100, 100);
        b.stop("github.com", 500, None, "HTTP 429").unwrap();
        let err = b.spend("github.com", Kind::Write, 600).unwrap_err();
        assert!(err.to_string().contains("stopped"), "{err}");
        b.spend("gitlab.com", Kind::Write, 600).unwrap();
        b.spend("github.com", Kind::Write, 500 + HOUR).unwrap();
    }

    #[test]
    fn reads_the_budgets_from_reviewers_toml() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("standards")).unwrap();
        std::fs::write(
            dir.path().join("standards/reviewers.toml"),
            "never = []\n[budgets]\nthreads = 5\nprs_per_day = 20\nwrites_per_hour = 150\n",
        )
        .unwrap();
        assert_eq!(
            Limits::load(dir.path()).unwrap(),
            Limits {
                writes_per_hour: 150,
                prs_per_day: 20
            }
        );
    }
}
