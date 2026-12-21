//! `health` in `record.json`: whether the recorder keeps up with the site
//! (`docs/rooting-json.md`, "The record"). The deploy passes the guide the
//! site shows before it, which the live Worker's `Recorder` should have
//! kept by then; the `cd` eval `live-record-keeps-up` fails when it hasn't
//! or the deploy couldn't read the record at all.

use bear_down_core::record::Entry;
use serde::{Deserialize, Serialize};

/// Whether the record keeps up with the site: the build the site showed
/// before this deploy should be in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    /// False when the record couldn't be read or is behind. First in the
    /// file, so the `cd` eval can look for `"health":{"ok":true`.
    pub ok: bool,
    pub recording: Recording,
    /// The `generated_at` of the live guide checked, or `None` when none
    /// was.
    pub live: Option<String>,
}

impl Default for Health {
    fn default() -> Self {
        Health {
            ok: true,
            recording: Recording::Unknown,
            live: None,
        }
    }
}

/// What the check found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Recording {
    /// The live build is in the record, by its time or its inputs key.
    Kept,
    /// The live build isn't in the record yet, but it is under an hour
    /// old or the newest kept build is within 30 hours of it.
    Waiting,
    /// In season, the live build has been up over an hour, isn't in the
    /// record, and the newest kept build is over 30 hours older (or there
    /// is none): the recorder has stopped keeping builds.
    Behind,
    /// The deploy couldn't read the record from D1.
    Unread,
    /// The live guide has no week: the season is over and nothing is kept.
    OffSeason,
    /// No live guide was given, or it couldn't be read. The site's own
    /// evals catch a guide that doesn't load.
    Unknown,
}

/// How much older than the live build the newest kept build may be.
pub const MAX_BEHIND_HOURS: i64 = 30;
/// How long a new build may wait for the recorder, which looks every 15
/// minutes.
pub const GRACE_HOURS: i64 = 1;

/// Seconds since 1970 for an RFC 3339 UTC time to the second
/// (`2026-12-21T07:50:15Z`), or `None` for anything else.
fn epoch_seconds(rfc3339: &str) -> Option<i64> {
    let (date, time) = rfc3339.strip_suffix('Z')?.split_once('T')?;
    let mut date = date.split('-').map(str::parse::<i64>);
    let (year, month, day) = (date.next()?.ok()?, date.next()?.ok()?, date.next()?.ok()?);
    let mut time = time.split(':').map(str::parse::<i64>);
    let (hour, minute, second) = (time.next()?.ok()?, time.next()?.ok()?, time.next()?.ok()?);
    let month = u32::try_from(month).ok().filter(|m| (1..=12).contains(m))?;
    let day = u32::try_from(day).ok().filter(|d| (1..=31).contains(d))?;
    Some(
        bear_down_core::kickoff::days_from_civil(year, month, day) * 86_400
            + hour * 3_600
            + minute * 60
            + second,
    )
}

/// Checks the record against the live guide. `entries` is `None` when the
/// record couldn't be read; `live` is the text of the `rooting.json` the
/// site showed before this deploy; `now` is this run's `generated_at`.
#[must_use]
pub fn health(entries: Option<&[Entry]>, live: Option<&str>, now: &str) -> Health {
    #[derive(Deserialize)]
    struct Live {
        generated_at: String,
        week: Option<u8>,
        #[serde(default)]
        inputs: Option<String>,
    }
    let Some(entries) = entries else {
        return Health {
            ok: false,
            recording: Recording::Unread,
            live: None,
        };
    };
    let Some(guide) = live.and_then(|text| serde_json::from_str::<Live>(text).ok()) else {
        return Health::default();
    };
    let checked = |recording: Recording| Health {
        ok: recording != Recording::Behind,
        recording,
        live: Some(guide.generated_at.clone()),
    };
    if guide.week.is_none() {
        return checked(Recording::OffSeason);
    }
    let kept = entries.iter().any(|entry| {
        entry.published_at == guide.generated_at
            || (entry.inputs.is_some() && entry.inputs == guide.inputs)
    });
    if kept {
        return checked(Recording::Kept);
    }
    let (Some(built), Some(now)) = (epoch_seconds(&guide.generated_at), epoch_seconds(now)) else {
        return checked(Recording::Unknown);
    };
    let newest = entries
        .iter()
        .filter_map(|entry| epoch_seconds(&entry.published_at))
        .max();
    let up_long_enough = now - built > GRACE_HOURS * 3_600;
    let far_behind = newest.is_none_or(|newest| built - newest > MAX_BEHIND_HOURS * 3_600);
    checked(if up_long_enough && far_behind {
        Recording::Behind
    } else {
        Recording::Waiting
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// A kept build with this time and inputs key.
    fn kept(at: &str, inputs: &str) -> Entry {
        Entry {
            published_at: at.to_string(),
            commit: None,
            model: Some("a".to_string()),
            inputs: Some(inputs.to_string()),
            simulator: None,
            simulations: None,
            season: 2026,
            week: 16,
            round: None,
            teams: BTreeMap::new(),
            games: Vec::new(),
        }
    }
    /// The live Bears guide as the site serves it.
    fn live(at: &str, week: Option<u8>, inputs: &str) -> String {
        serde_json::json!({ "generated_at": at, "season": 2026, "week": week, "inputs": inputs })
            .to_string()
    }

    #[test]
    fn a_live_build_the_recorder_missed_for_30_hours_is_behind() {
        let kept = kept("2026-12-18T06:00:00Z", "k1");
        let entries = std::slice::from_ref(&kept);
        let check = |guide: &str, now: &str| health(Some(entries), Some(guide), now).recording;
        let now = "2026-12-21T08:00:00Z";
        // Kept by its time, or by its inputs key (a later build of the same odds).
        assert_eq!(
            check(&live("2026-12-18T06:00:00Z", Some(16), "k9"), now),
            Recording::Kept
        );
        assert_eq!(
            check(&live("2026-12-20T06:00:00Z", Some(16), "k1"), now),
            Recording::Kept
        );
        // Not kept, up two days and three days newer than the newest kept build.
        let missed = health(
            Some(entries),
            Some(&live("2026-12-21T06:00:00Z", Some(16), "k2")),
            now,
        );
        assert_eq!((missed.ok, missed.recording), (false, Recording::Behind));
        assert_eq!(missed.live.as_deref(), Some("2026-12-21T06:00:00Z"));
        // Under an hour up: the recorder gets its four looks first.
        assert_eq!(
            check(&live("2026-12-21T07:30:00Z", Some(16), "k2"), now),
            Recording::Waiting
        );
        // Within 30 hours of the newest kept build.
        assert_eq!(
            check(&live("2026-12-19T06:00:00Z", Some(16), "k2"), now),
            Recording::Waiting
        );
        // Past the season nothing is kept, so nothing is behind.
        assert_eq!(
            check(&live("2026-12-21T06:00:00Z", None, "k2"), now),
            Recording::OffSeason
        );
        // An empty record in season is behind once the build has been up an hour.
        assert_eq!(
            health(
                Some(&[]),
                Some(&live("2026-12-21T06:00:00Z", Some(16), "k2")),
                now
            )
            .recording,
            Recording::Behind
        );
    }

    #[test]
    fn a_record_that_cant_be_read_or_a_missing_live_guide_is_reported() {
        let unread = health(
            None,
            Some(&live("2026-12-21T06:00:00Z", Some(16), "k")),
            "now",
        );
        assert_eq!((unread.ok, unread.recording), (false, Recording::Unread));
        let unknown = health(Some(&[]), None, "2026-12-21T08:00:00Z");
        assert_eq!((unknown.ok, unknown.recording), (true, Recording::Unknown));
        let not_a_guide = health(Some(&[]), Some("<html>"), "2026-12-21T08:00:00Z");
        assert_eq!(not_a_guide.recording, Recording::Unknown);
    }

    #[test]
    fn times_are_read_to_the_second() {
        assert_eq!(epoch_seconds("1970-01-02T00:00:01Z"), Some(86_401));
        assert_eq!(
            epoch_seconds("2026-12-21T07:50:15Z").map(|s| s % 86_400),
            Some(7 * 3_600 + 50 * 60 + 15)
        );
        assert_eq!(epoch_seconds("2026-12-21"), None);
        assert_eq!(epoch_seconds("2026-13-01T00:00:00Z"), None);
        assert_eq!(epoch_seconds("now"), None);
    }
}
