//! The words a place says, written once for both the web app and the pages
//! `bear_down page` prerenders (decision 0021, step 5), so a word change is
//! one edit. Each function takes plain values, not either crate's types;
//! each crate keeps its own markup.

pub mod how;
pub mod schedule;
pub mod watch;

/// A chance or a change in one as a percent, with as many places as it
/// needs to show: "62%", "1.2%", "0.19%", "<0.001%".
pub fn percent(p: f64) -> String {
    let pct = p * 100.0;
    let a = pct.abs();
    if a == 0.0 {
        "0%".to_string()
    } else if a >= 10.0 {
        format!("{pct:.0}%")
    } else if a >= 1.0 {
        format!("{pct:.1}%")
    } else if a >= 0.1 {
        format!("{pct:.2}%")
    } else if a >= 0.001 {
        format!("{pct:.3}%")
    } else if pct > 0.0 {
        "<0.001%".to_string()
    } else {
        "-<0.001%".to_string()
    }
}

/// A swing in favor of the team to root for: always shown as a gain, as in
/// "+1.8%".
pub fn gain(swing: f64) -> String {
    format!("+{}", percent(swing.abs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percents_keep_the_places_they_need() {
        assert_eq!(percent(0.0), "0%");
        assert_eq!(percent(0.62), "62%");
        assert_eq!(percent(0.0123), "1.2%");
        assert_eq!(percent(0.0019), "0.19%");
        assert_eq!(percent(0.00001), "0.001%");
        assert_eq!(percent(1e-9), "<0.001%");
        assert_eq!(percent(-1e-9), "-<0.001%");
        assert_eq!(gain(-0.0123), "+1.2%");
    }
}
