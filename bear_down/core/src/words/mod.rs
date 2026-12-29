//! The words a place says, written once for both the web app and the pages
//! `bear_down page` prerenders (decision 0021, step 5), so a word change is
//! one edit. Each function takes plain values, not either crate's types;
//! each crate keeps its own markup.

pub mod costs_playoffs;
pub mod how;
pub mod listen;
pub mod schedule;
pub mod settled;
pub mod watch;
pub mod week;

/// A chance or a change in one as a percent, with as many places as it
/// needs to show: "62%", "1.2%", "0.19%", "<0.001%". Only a certain chance
/// says "100%" (or "0%"): from 99.5% it reads "99.6%", then ">99.9%", since a
/// fan reads 100% as clinched.
pub fn percent(p: f64) -> String {
    let pct = p * 100.0;
    let a = pct.abs();
    if a == 0.0 {
        "0%".to_string()
    } else if (99.95..100.0).contains(&a) {
        let sign = if pct < 0.0 { "-" } else { "" };
        format!("{sign}>99.9%")
    } else if (99.5..100.0).contains(&a) {
        format!("{pct:.1}%")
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

/// What the picks do for the fan, in the scoreboard under the team's
/// name: the first thing a newcomer reads that isn't a number or a cry
/// (decision 0021, part 4: 15 words or fewer).
pub fn purpose(nickname: &str) -> String {
    format!("Who to root for this week to help the {nickname}.")
}

/// The same for a week still to come.
pub fn purpose_ahead(nickname: &str, week: u8) -> String {
    format!("Who to root for in week {week} to help the {nickname}.")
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

    #[test]
    fn the_purpose_reads_right_for_every_team() {
        assert_eq!(
            purpose("Bears"),
            "Who to root for this week to help the Bears."
        );
        for team in crate::names::ALL {
            let nickname = crate::names::nickname(team);
            assert!(purpose(nickname).split_whitespace().count() <= 15);
        }
    }

    #[test]
    fn only_a_certain_chance_says_100_percent() {
        assert_eq!(percent(0.994), "99%");
        assert_eq!(percent(0.995), "99.5%");
        assert_eq!(percent(0.99631), "99.6%");
        assert_eq!(percent(0.9994), "99.9%");
        assert_eq!(percent(0.9999), ">99.9%");
        assert_eq!(percent(0.99996), ">99.9%");
        assert_eq!(percent(-0.99996), "->99.9%");
        assert_eq!(percent(1.0), "100%");
    }
}
