//! `whole-sum <games.csv> <year> <week> <team> <ways> <leave> <wins>...`: times parts of a
//! season as it stood before `week`, to say what the whole sum would cost.
//!
//! `ways` is how many of the ways the 16 single games can go to time,
//! spread evenly over all of them. Each is timed for every `wins` our team
//! may end on. `leave` is the share of the least likely lines to drop from
//! each pair (their chance then counts as open). Nothing is played out at
//! random.

use std::error::Error;
use std::time::Instant;

use bear_down_core::{Schedule, Team};
use bear_down_whole_sum::{League, Whole, fixtures};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, year, week, team, ways, leave, wins @ ..] = &args[..] else {
        return Err(
            "usage: whole-sum <games.csv> <year> <week> <team> <ways> <leave> <wins>...".into(),
        );
    };
    let year: u16 = year.parse()?;
    let leave: f64 = leave.parse()?;
    let team = Team::from_abbr(team).ok_or("no such team")?;
    // "3" times three ways; "1/3" only the second of the three.
    let (only, ways) = match ways.split_once('/') {
        Some((only, ways)) => (Some(only.parse::<usize>()?), ways.parse::<usize>()?),
        None => (None, ways.parse::<usize>()?),
    };
    let schedule = Schedule::parse(&std::fs::read_to_string(path)?)?.as_of(year, week.parse()?)?;
    let season = schedule.season(year).ok_or("no such season")?;
    // The time doesn't depend on the chances, only on none being 0 or 1.
    let games = fixtures(&season, |_, _| 0.5).ok_or("a game ended tied")?;
    let league = League::new(team.conference(), &games)?;
    let whole = Whole::new(&league);
    let number = league
        .number(team)
        .ok_or("the team isn't in its conference")?;
    println!("{} ways the single games can go", whole.singles.len());
    if wins.is_empty() {
        // No wins to time: the whole sum, every part.
        let start = Instant::now();
        let sum = whole.all(number, leave);
        println!("the whole sum took {:.1} s", start.elapsed().as_secs_f64());
        for seed in 1..8 {
            let (least, most) = sum.reach(seed);
            println!("seed {seed} or better: {least:.6} to {most:.6}");
        }
        println!(
            "left open: {:.6}, of it our own division's order: {:.6}",
            sum.open, sum.loose
        );
        return Ok(());
    }
    println!("way wins mine_s other_s join_s winner wild heads wilds added asked");
    for step in (0..ways).filter(|&step| only.is_none_or(|only| only == step)) {
        // Spread over every game, not only the last few.
        let way =
            whole.singles[(step * whole.singles.len() / ways.max(1) + step * 40_503 + 12_345)
                % whole.singles.len()];
        let singles = whole.singles(way);
        if wins.first().is_some_and(|wins| wins == "all") {
            // The whole part, every number of wins: with even chances every
            // way is as likely, so parts average to the whole sum.
            let start = Instant::now();
            let mut total = bear_down_whole_sum::part::Sum::default();
            for wins in 0..=17 {
                let mine = whole.mine(number, &singles, wins);
                let other = whole.other(number, &singles, wins);
                total = total.plus(&whole.part(number, &singles, &mine, &other).0);
            }
            print!("{:#06x} all {:.1}", way.0, start.elapsed().as_secs_f64());
            for seed in 1..8 {
                let (least, most) = total.reach(seed);
                print!(" {least:.6} {most:.6}");
            }
            println!(" open {:.6} loose {:.6}", total.open, total.loose);
            continue;
        }
        for wins in wins {
            let wins: u8 = wins.parse()?;
            let start = Instant::now();
            let mut mine = whole.mine(number, &singles, wins);
            mine.trim(leave);
            let mine_time = start.elapsed().as_secs_f64();
            let start = Instant::now();
            let mut other = whole.other(number, &singles, wins);
            other.trim(leave);
            let other_time = start.elapsed().as_secs_f64();
            let start = Instant::now();
            let (sum, work) = whole.part(number, &singles, &mine, &other);
            let join_time = start.elapsed().as_secs_f64();
            let level: f64 = sum.best.iter().sum();
            println!(
                "{:#06x} {wins} {mine_time:.2} {other_time:.2} {join_time:.2} {} {} {} {} {} {} level {level:.6}",
                way.0,
                mine.winner.len(),
                mine.wild.len(),
                other.heads.len(),
                other.wilds.len(),
                work.seeds,
                work.asks,
            );
        }
    }
    Ok(())
}
