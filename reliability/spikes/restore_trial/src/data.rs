//! The rows the trial writes, and what a restore to a time should give back.

/// One row every few seconds, each holding the database's own clock, so the
/// newest row says which moment a restore went back to.
pub const SCHEMA: &str = "CREATE TABLE ticks (id INTEGER PRIMARY KEY, at INTEGER NOT NULL);";
pub const TICK: &str = "INSERT INTO ticks (at) VALUES (unixepoch());";
pub const TICKS: &str = "SELECT at FROM ticks ORDER BY at;";

/// Seconds after a row's time that a restore asks for, so the row is surely
/// in and the next one is not.
const AFTER: u64 = 4;

/// Which times to ask for: `count` of them, spread evenly over the rows
/// from `from` on, the first and the last included.
pub fn probes(ticks: &[u64], from: usize, count: usize) -> Vec<u64> {
    let rows = ticks.get(from..).unwrap_or_default();
    let Some(last) = rows.len().checked_sub(1) else {
        return Vec::new();
    };
    let gaps = count.saturating_sub(1).max(1);
    let mut out: Vec<u64> = (0..count)
        .filter_map(|i| rows.get(i * last / gaps))
        .map(|at| at + AFTER)
        .collect();
    out.dedup();
    out
}

/// A time of day, UTC.
pub fn clock(at: u64) -> String {
    format!("{:02}:{:02}:{:02}", at / 3600 % 24, at / 60 % 60, at % 60)
}

/// What a restore to `asked` gave: `got` is the newest row's time after it,
/// `ticks` every row there was before it.
pub fn verdict(ticks: &[u64], asked: u64, got: Option<u64>) -> String {
    let due = ticks.iter().copied().filter(|at| *at <= asked).max();
    let asked = clock(asked);
    match (got, due) {
        (Some(got), Some(due)) if got == due => format!("asked {asked}: right"),
        (Some(got), Some(due)) => format!(
            "asked {asked}: newest row {}, {} s too {}",
            clock(got),
            got.abs_diff(due),
            if got < due { "old" } else { "new" }
        ),
        (None, _) => format!("asked {asked}: no rows at all"),
        (_, None) => format!("asked {asked}: before the first row"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: [u64; 5] = [100, 110, 120, 130, 140];

    #[test]
    fn probes_run_from_the_first_row_to_the_last() {
        assert_eq!(probes(&ROWS, 0, 3), [104, 124, 144]);
        assert_eq!(probes(&ROWS, 3, 2), [134, 144]);
        assert_eq!(probes(&ROWS, 4, 3), [144]);
        assert!(probes(&ROWS, 9, 3).is_empty());
        assert!(probes(&[], 0, 3).is_empty());
    }

    #[test]
    fn a_verdict_says_how_far_off() {
        assert_eq!(verdict(&ROWS, 124, Some(120)), "asked 00:02:04: right");
        assert!(verdict(&ROWS, 144, Some(110)).ends_with("30 s too old"));
        assert!(verdict(&ROWS, 104, Some(140)).ends_with("40 s too new"));
        assert!(verdict(&ROWS, 104, None).ends_with("no rows at all"));
    }

    #[test]
    fn clocks_are_utc() {
        assert_eq!(clock(1_798_165_841), "02:30:41");
    }
}
