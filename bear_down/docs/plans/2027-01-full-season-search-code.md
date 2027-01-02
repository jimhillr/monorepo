# The trial's code: picks from a full season set

The one source file of the trial reported in
[picks from a full season set](2027-01-full-season-search.md). It is kept
here as text, not as a crate, so it is not built, tested or linted, and it
carries every score that was tried, the poor ones included.

To run it again, make a scratch crate outside the Bear Down workspace with
`bear_down_core` as a path dependency, save the block below as
`src/main.rs`, and build with `--release`.

```text
picks_trial <games.csv> <season> <results known through week> <TEAM> [restarts]
MODE=report  picks_trial ...   one line per week: seed, picks settled, picks kept
MODE=final   picks_trial ...   the combined method
MODE=grad    picks_trial ...   picks as chances (sampled, dropped)
```

The score called `Adopted2` is "nearer door, top 7 list, tiebreaker stock,
real division order". `Smooth1` is the average seed one result away.
`SeedSafeFar` is the exact version's order.

```rust
//! Trial: full-season picks by greedy fill plus local search.
//! Uses only plain facts from bear_down_core: schedule, results, standings and tiebreakers.
use bear_down_core::{Outcome, Record, Schedule, Standings, Team};
use std::cmp::Ordering;
use std::time::Instant;

#[derive(Clone)]
struct G {
    home: Team,
    away: Team,
    known: Option<Outcome>,
}

struct Ctx {
    games: Vec<G>,
    s: Team,
    free: Vec<usize>, // games the search may flip
    own: Vec<usize>,  // the selected team's own open games
    evals: std::cell::Cell<u64>,
}

type State = Vec<bool>; // true = home wins (ignored for known games)

impl Ctx {
    fn standings(&self, st: &State) -> Standings {
        let mut t = Standings::new();
        for (i, g) in self.games.iter().enumerate() {
            let o = g.known.unwrap_or(if st[i] {
                Outcome::HomeWin
            } else {
                Outcome::AwayWin
            });
            t.add_result(g.home, g.away, o);
        }
        t
    }
    fn seed(&self, t: &Standings) -> usize {
        let seeds = t.seeds(self.s.conference(), 3, &mut |_| 0);
        seeds.iter().position(|x| *x == self.s).map_or(8, |p| p + 1)
    }
}

fn half(r: Record) -> i32 {
    2 * r.wins as i32 + r.ties as i32
}

/// Two-team tiebreak between s and t. Returns (layer, sign): sign > 0 means s wins it.
fn tiebreak(t: &Standings, s: Team, o: Team) -> (u32, i32, f64) {
    let gap = std::cell::Cell::new(0.0f64);
    let cmp = |a: Record, b: Record| {
        gap.set((a.pct() - b.pct()).abs());
        match a.cmp_pct(b) {
            Ordering::Greater => 1,
            Ordering::Less => -1,
            Ordering::Equal => 0,
        }
    };
    let h = t.record_against(s, o);
    if h.games() > 0 {
        let c = cmp(h, t.record_against(o, s));
        if c != 0 {
            return (1, c, gap.get());
        }
    }
    let same_div = s.division() == o.division();
    let same_conf = s.conference() == o.conference();
    let common = |min: u32| -> i32 {
        let (mut a, mut b) = (Record::default(), Record::default());
        for x in Team::all() {
            if x == s || x == o {
                continue;
            }
            let (ra, rb) = (t.record_against(s, x), t.record_against(o, x));
            if ra.games() > 0 && rb.games() > 0 {
                a += ra;
                b += rb;
            }
        }
        if a.games() < min || b.games() < min {
            0
        } else {
            cmp(a, b)
        }
    };
    if same_div {
        let c = cmp(t.division_record(s), t.division_record(o));
        if c != 0 {
            return (2, c, gap.get());
        }
        let c = common(1);
        if c != 0 {
            return (3, c, gap.get());
        }
        let c = cmp(t.conference_record(s), t.conference_record(o));
        if c != 0 {
            return (4, c, gap.get());
        }
    } else if same_conf {
        let c = cmp(t.conference_record(s), t.conference_record(o));
        if c != 0 {
            return (2, c, gap.get());
        }
        let c = common(4);
        if c != 0 {
            return (3, c, gap.get());
        }
    }
    let c = cmp(t.strength_of_victory(s), t.strength_of_victory(o));
    if c != 0 {
        return (5, c, gap.get());
    }
    let c = cmp(t.strength_of_schedule(s), t.strength_of_schedule(o));
    if c != 0 {
        return (6, c, gap.get());
    }
    (7, 0, 0.0)
}

/// Signed magic number of s against o: swings s needs to finish ahead (positive),
/// or minus the swings o needs to get past s (negative). `frac` adds a small
/// fraction for how deep the tiebreak was decided.
fn magic(t: &Standings, s: Team, o: Team, frac: bool) -> f64 {
    let d = f64::from(half(t.record(o)) - half(t.record(s))) / 2.0;
    let (layer, sign, gap) = tiebreak(t, s, o);
    let soft = if frac {
        0.06 * f64::from(layer - 1) + 0.15 * (1.0 - gap.min(1.0))
    } else {
        0.0
    };
    // behind or level and o holds the tie: one more swing needed. Ahead or level and s holds it: o needs one more.
    if sign == -1 && d >= 0.0 {
        d + 1.0 - soft
    } else if sign == 1 && d <= 0.0 {
        d - 1.0 + soft
    } else {
        d
    }
}

/// Division magic number (toughest rival), conference sum, 7th largest conference number, weighted top 7.
fn two_numbers(t: &Standings, s: Team) -> (f64, f64, f64, f64) {
    let mg = |o: Team| magic(t, s, o, true).max(0.0);
    let d = s
        .division()
        .teams()
        .into_iter()
        .filter(|o| *o != s)
        .map(mg)
        .fold(0.0, f64::max);
    let mut v: Vec<f64> = s.conference().teams().filter(|o| *o != s).map(mg).collect();
    v.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
    let csum = v.iter().sum();
    let lad = (0..7).map(|k| v[k] * 8f64.powi(k as i32)).sum();
    (d, csum, v[6], lad)
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Metric {
    SumConf,
    SumConfFrac,
    SumLeague,
    Seat,
    SeedOnly,
    Count,
    Sqrt,
    SeatPure,
    Top7Large,
    Top7Seats,
    Ladder7,
    Doors,
    DivThenConf,
    ConfThenDiv,
    Weighted,
    Closer,
    TwoDoor,
    TwoDoorB,
    Adopted,
    Adopted2,
    Smooth1,
    SmoothR,
    SeedSafeFar,
}

fn cost(c: &Ctx, st: &State, m: Metric) -> f64 {
    c.evals.set(c.evals.get() + 1);
    let t = c.standings(st);
    let s = c.s;
    match m {
        Metric::SumConf | Metric::SumConfFrac => s
            .conference()
            .teams()
            .filter(|o| *o != s)
            .map(|o| magic(&t, s, o, m == Metric::SumConfFrac).max(0.0))
            .sum(),
        Metric::SumLeague => Team::all()
            .filter(|o| *o != s)
            .map(|o| magic(&t, s, o, false).max(0.0))
            .sum(),
        Metric::SeedOnly => c.seed(&t) as f64,
        Metric::SeedSafeFar => {
            // exact seed is the judge, then the exact neighbor average, then the far-sighted guide breaks ties
            let near = cost(c, st, Metric::Smooth1);
            let far = cost(c, st, Metric::Adopted2);
            1e13 * near + far
        }
        Metric::Smooth1 => {
            // the seed, plus the average seed over every set one result away (own games included)
            let mut sum = 0.0;
            let mut n = 0.0;
            let mut w = st.clone();
            for &i in c.free.iter().chain(c.own.iter()) {
                w[i] = !w[i];
                sum += c.seed(&c.standings(&w)) as f64;
                n += 1.0;
                w[i] = !w[i];
            }
            c.seed(&t) as f64 + if n > 0.0 { sum / n } else { 0.0 }
        }
        Metric::SmoothR => {
            // the seed, plus the average seed when each open game goes wrong with a fixed chance (same dice every time)
            let mut rng = Rng(0x2545_F491_4F6C_DD1D);
            let mut sum = 0.0;
            for _ in 0..64 {
                let mut w = st.clone();
                for &i in c.free.iter().chain(c.own.iter()) {
                    if rng.next() % 100 < 15 {
                        w[i] = !w[i];
                    }
                }
                sum += c.seed(&c.standings(&w)) as f64;
            }
            c.seed(&t) as f64 + sum / 64.0
        }
        Metric::Adopted | Metric::Adopted2 => {
            let (mut d, _, l7, lad) = two_numbers(&t, s);
            if m == Metric::Adopted2 {
                d = if t.division_ranking(s.division(), &mut |_| 0)[0] == s {
                    0.0
                } else {
                    d.max(0.5)
                };
            }
            let stock = 1e-5 * t.conference_record(s).pct()
                + 1e-6 * t.strength_of_victory(s).pct()
                + 1e-7 * t.strength_of_schedule(s).pct();
            1e9 * d.min(l7) + lad + 1e-3 * d - stock
        }
        Metric::DivThenConf
        | Metric::ConfThenDiv
        | Metric::Weighted
        | Metric::Closer
        | Metric::TwoDoor
        | Metric::TwoDoorB => {
            let (d, csum, l7, lad) = two_numbers(&t, s);
            match m {
                Metric::DivThenConf => 1e4 * d + csum,
                Metric::ConfThenDiv => 1e4 * csum + d,
                Metric::Weighted => 3.0 * d + csum,
                Metric::Closer => 1e4 * d.min(l7) + d + csum,
                Metric::TwoDoor => 1e9 * d.min(l7) + 1e7 * d + lad,
                _ => 1e9 * d.min(l7) + lad + 1e-3 * d,
            }
        }
        Metric::Doors => {
            let mg = |o: Team| magic(&t, s, o, true);
            let mut pool = Vec::new();
            let mut mdiv = 0.0f64;
            let mut sum = 0.0;
            for dv in s.conference().divisions() {
                let mut v: Vec<f64> = dv.teams().into_iter().filter(|o| *o != s).map(mg).collect();
                sum += v.iter().map(|x| x.max(0.0)).sum::<f64>();
                v.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
                if dv == s.division() {
                    mdiv = v[0];
                }
                pool.extend_from_slice(&v[1..]);
            }
            pool.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
            100.0 * mdiv.min(pool[2]).max(0.0) + sum
        }
        Metric::Top7Large | Metric::Ladder7 => {
            let mut v: Vec<f64> = s
                .conference()
                .teams()
                .filter(|o| *o != s)
                .map(|o| magic(&t, s, o, true).max(0.0))
                .collect();
            v.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
            if m == Metric::Top7Large {
                v[..7].iter().sum()
            } else {
                (0..7).map(|k| v[k] * 8f64.powi(k as i32)).sum()
            }
        }
        Metric::Top7Seats => t
            .seeds(s.conference(), 3, &mut |_| 0)
            .into_iter()
            .filter(|o| *o != s)
            .map(|o| magic(&t, s, o, true).max(0.0))
            .sum(),
        Metric::Count => s
            .conference()
            .teams()
            .filter(|o| *o != s)
            .map(|o| {
                let v = magic(&t, s, o, true).max(0.0);
                if v > 0.0 { 1.0 + 0.01 * v } else { 0.0 }
            })
            .sum(),
        Metric::Sqrt => s
            .conference()
            .teams()
            .filter(|o| *o != s)
            .map(|o| magic(&t, s, o, true).max(0.0).sqrt())
            .sum(),
        Metric::Seat | Metric::SeatPure => {
            let seeds = t.seeds(s.conference(), 3, &mut |_| 0);
            let mut seed = seeds.iter().position(|x| *x == s).map_or(8, |p| p + 1);
            let mg = |o: Team| magic(&t, s, o, true);
            let mdiv = s
                .division()
                .teams()
                .into_iter()
                .filter(|o| *o != s)
                .map(mg)
                .fold(f64::MIN, f64::max);
            let mut d: Vec<f64> = s
                .conference()
                .divisions()
                .into_iter()
                .filter(|dv| *dv != s.division())
                .map(|dv| dv.teams().into_iter().map(mg).fold(f64::MIN, f64::max))
                .collect();
            d.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
            let mut pool: Vec<f64> = s
                .conference()
                .teams()
                .filter(|o| *o != s && !seeds[..4].contains(o))
                .map(mg)
                .collect();
            pool.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
            let seat = [
                mdiv.max(d[0]),
                mdiv.max(d[1]),
                mdiv.max(d[2]),
                mdiv,
                mdiv.min(pool[0]),
                mdiv.min(pool[1]),
                mdiv.min(pool[2]),
            ];
            if m == Metric::SeatPure {
                seed = seat.iter().position(|v| *v <= 0.0).map_or(8, |p| p + 1);
            }
            let climb = if seed > 1 {
                seat[seed - 2].max(0.0)
            } else {
                0.0
            };
            let hold = if seed <= 7 { seat[seed - 1] } else { 0.0 };
            1000.0 * seed as f64 + 40.0 * climb + hold
        }
    }
}

/// Greedy fill: each game alone, by the two teams' labels; home team on equal labels.
fn greedy(c: &Ctx, schedule_first: bool) -> State {
    let s = c.s;
    let mut on_sched = [false; 32];
    for g in &c.games {
        if g.home == s {
            on_sched[g.away.index()] = true;
        }
        if g.away == s {
            on_sched[g.home.index()] = true;
        }
    }
    let label = |t: Team| -> u8 {
        if t == s {
            return 0;
        }
        if t.division() == s.division() {
            return 9;
        }
        let conf = t.conference() == s.conference();
        let on = on_sched[t.index()];
        match (conf, on, schedule_first) {
            (false, true, _) => 1,
            (false, false, false) => 2,
            (true, true, false) => 3,
            (true, true, true) => 2,
            (false, false, true) => 3,
            (true, false, _) => 4,
        }
    };
    c.games
        .iter()
        .map(|g| label(g.home) <= label(g.away))
        .collect()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn team_wins(g: &G, home_wins: bool, t: Team) -> bool {
    (g.home == t) == home_wins
}

/// All compound moves, in rounds: series, team sweeps, record-neutral swaps.
fn compound_moves(c: &Ctx, st: &State, round: usize) -> Vec<State> {
    let mut out = Vec::new();
    match round {
        0 => {
            // both games of a home-and-away pair
            for (a, &i) in c.free.iter().enumerate() {
                for &j in &c.free[a + 1..] {
                    let (x, y) = (&c.games[i], &c.games[j]);
                    if x.home == y.away && x.away == y.home {
                        let mut n = st.clone();
                        n[i] = !n[i];
                        n[j] = !n[j];
                        out.push(n);
                    }
                }
            }
        }
        1 => {
            // one team wins, or loses, all its open games
            for t in Team::all() {
                for win in [true, false] {
                    let mut n = st.clone();
                    let mut changed = false;
                    for &i in &c.free {
                        let g = &c.games[i];
                        if g.home == t || g.away == t {
                            let want = (g.home == t) == win;
                            if n[i] != want {
                                n[i] = want;
                                changed = true;
                            }
                        }
                    }
                    if changed {
                        out.push(n);
                    }
                }
            }
        }
        _ => {
            // a team swaps one open win for one open loss: same record, different victims
            for t in Team::all() {
                let mine: Vec<usize> = c
                    .free
                    .iter()
                    .copied()
                    .filter(|&i| c.games[i].home == t || c.games[i].away == t)
                    .collect();
                for &i in &mine {
                    for &j in &mine {
                        if team_wins(&c.games[i], st[i], t) && !team_wins(&c.games[j], st[j], t) {
                            let mut n = st.clone();
                            n[i] = !n[i];
                            n[j] = !n[j];
                            out.push(n);
                        }
                    }
                }
            }
        }
    }
    out
}

fn climb(c: &Ctx, mut st: State, m: Metric, big_moves: bool) -> (State, f64) {
    let mut cur = cost(c, &st, m);
    loop {
        // best single flip
        let mut best: Option<(State, f64)> = None;
        for &i in &c.free {
            let mut n = st.clone();
            n[i] = !n[i];
            let v = cost(c, &n, m);
            if v < cur - 1e-9 && best.as_ref().is_none_or(|b| v < b.1) {
                best = Some((n, v));
            }
        }
        if best.is_none() && big_moves {
            for round in 0..3 {
                for n in compound_moves(c, &st, round) {
                    let v = cost(c, &n, m);
                    if v < cur - 1e-9 && best.as_ref().is_none_or(|b| v < b.1) {
                        best = Some((n, v));
                    }
                }
                if best.is_some() {
                    break;
                }
            }
        }
        match best {
            Some((n, v)) => {
                st = n;
                cur = v;
            }
            None => return (st, cur),
        }
    }
}

fn search(c: &Ctx, start: State, m: Metric, big_moves: bool, restarts: usize) -> (State, f64) {
    let (mut best, mut bc) = climb(c, start, m, big_moves);
    let mut rng = Rng(0x9E37_79B9_7F4A_7C15);
    if c.free.is_empty() {
        return (best, bc);
    }
    for r in 0..restarts {
        let mut n = best.clone();
        for _ in 0..(2 + r % 6) {
            let i = c.free[rng.below(c.free.len())];
            n[i] = !n[i];
        }
        let (n, v) = climb(c, n, m, big_moves);
        if v <= bc {
            best = n;
            bc = v;
        }
    }
    (best, bc)
}

/// How many single open games would cost s its seed if they went the other way.
fn fragility(c: &Ctx, st: &State) -> usize {
    let base = c.seed(&c.standings(st));
    c.free
        .iter()
        .filter(|&&i| {
            let mut n = st.clone();
            n[i] = !n[i];
            c.seed(&c.standings(&n)) > base
        })
        .count()
}

/// Picks as chances: follow the slope of the expected seed until picks firm up.
fn chances(c: &Ctx, seed: u64) -> Vec<f64> {
    let n = c.free.len();
    let base = greedy(c, false);
    let lean: f64 = std::env::var("LEAN")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(0.0);
    let mut theta: Vec<f64> = c
        .free
        .iter()
        .map(|&i| if base[i] { lean } else { -lean })
        .collect();
    let mut rng = Rng(seed);
    let samples: usize = std::env::var("SAMPLES")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(4096);
    for _ in 0..60 {
        let p: Vec<f64> = theta.iter().map(|t| 1.0 / (1.0 + (-t).exp())).collect();
        let (mut sh, mut nh, mut sa, mut na) =
            (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        let mut st = base.clone();
        for _ in 0..samples {
            for (k, &i) in c.free.iter().enumerate() {
                st[i] = ((rng.next() >> 11) as f64 / (1u64 << 53) as f64) < p[k];
            }
            let sd = c.seed(&c.standings(&st)) as f64;
            for (k, &i) in c.free.iter().enumerate() {
                if st[i] {
                    sh[k] += sd;
                    nh[k] += 1.0
                } else {
                    sa[k] += sd;
                    na[k] += 1.0
                }
            }
        }
        for k in 0..n {
            if nh[k] > 0.0 && na[k] > 0.0 {
                let g = sh[k] / nh[k] - sa[k] / na[k];
                theta[k] = (theta[k] - 2.0 * g).clamp(-8.0, 8.0);
            }
        }
    }
    theta.iter().map(|t| 1.0 / (1.0 + (-t).exp())).collect()
}

fn build(sched: &Schedule, season: u16, cutoff: u8, s: Team) -> Ctx {
    let games: Vec<G> = sched
        .season(season)
        .expect("season")
        .regular_season()
        .map(|g| G {
            home: Team::from_abbr(&g.home_team).expect("home"),
            away: Team::from_abbr(&g.away_team).expect("away"),
            known: if g.week <= cutoff { g.outcome() } else { None },
        })
        .collect();
    let free = games
        .iter()
        .enumerate()
        .filter(|(_, g)| g.known.is_none() && g.home != s && g.away != s)
        .map(|(i, _)| i)
        .collect();
    let own = games
        .iter()
        .enumerate()
        .filter(|(_, g)| g.known.is_none() && (g.home == s || g.away == s))
        .map(|(i, _)| i)
        .collect();
    Ctx {
        games,
        s,
        free,
        own,
        evals: std::cell::Cell::new(0),
    }
}

/// Per cutoff week: seed reached, how many open picks the metric settles, and how many picks match the week before.
fn report(sched: &Schedule, season: u16, s: Team, name: &str, restarts: usize) {
    let m = Metric::Adopted2;
    let mut prev: Option<State> = None;
    for cutoff in 0..=17u8 {
        let c = build(sched, season, cutoff, s);
        let (fin, base) = search(&c, greedy(&c, false), m, true, restarts);
        let (mut whole, mut frac, mut none) = (0, 0, 0);
        for &i in &c.free {
            let mut n = fin.clone();
            n[i] = !n[i];
            let dlt = (cost(&c, &n, m) - base).abs();
            if dlt >= 0.5 {
                whole += 1
            } else if dlt > 1e-12 {
                frac += 1
            } else {
                none += 1
            }
        }
        let (mut same, mut both) = (0, 0);
        if let Some(p) = &prev {
            for &i in &c.free {
                both += 1;
                if p[i] == fin[i] {
                    same += 1
                }
            }
        }
        println!(
            "{season},{name},{cutoff},{},{},{whole},{frac},{none},{same},{both}",
            c.free.len(),
            c.seed(&c.standings(&fin))
        );
        prev = Some(fin);
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let text = std::fs::read_to_string(&a[1]).expect("csv");
    let season: u16 = a[2].parse().expect("season");
    let cutoff: u8 = a[3].parse().expect("cutoff week");
    let s = Team::from_abbr(&a[4]).expect("team");
    let restarts: usize = a.get(5).map_or(8, |x| x.parse().expect("restarts"));
    let lock_own = a.get(6).is_none_or(|x| x != "unlock");
    let sched = Schedule::parse(&text).expect("parse");
    if std::env::var("MODE").is_ok_and(|m| m == "grad") {
        let c = build(&sched, season, cutoff, s);
        let base = greedy(&c, false);
        let t0 = Instant::now();
        let p1 = chances(&c, 0x9E37_79B9_7F4A_7C15);
        let ms = t0.elapsed().as_millis();
        let p2 = chances(&c, 0x1234_5678_9ABC_DEF1);
        let round = |p: &[f64]| -> State {
            let mut st = base.clone();
            for (k, &i) in c.free.iter().enumerate() {
                if (p[k] - 0.5).abs() >= 0.1 {
                    st[i] = p[k] > 0.5;
                }
            }
            st
        };
        let (s1, s2) = (round(&p1), round(&p2));
        let firm = p1.iter().filter(|x| **x < 0.05 || **x > 0.95).count();
        let open = p1.iter().filter(|x| (**x - 0.5).abs() < 0.1).count();
        let same = c.free.iter().filter(|&&i| s1[i] == s2[i]).count();
        let raw = c.seed(&c.standings(&s1));
        let raw2 = c.seed(&c.standings(&s2));
        let t1 = Instant::now();
        let (pol, _) = climb(&c, s1.clone(), Metric::Smooth1, false);
        let ms2 = t1.elapsed().as_millis();
        println!(
            "{season},{cutoff},{},{},{raw},{raw2},{},{firm},{open},{same},{ms},{ms2},{}",
            a[4],
            c.free.len(),
            c.seed(&c.standings(&pol)),
            fragility(&c, &pol)
        );
        return;
    }
    if std::env::var("MODE").is_ok_and(|m| m == "final") {
        let c = build(&sched, season, cutoff, s);
        let t0 = Instant::now();
        let start = greedy(&c, false);
        let mut best = start.clone();
        let mut bs = c.seed(&c.standings(&best));
        for m in [Metric::Adopted2, Metric::Seat, Metric::SeedOnly] {
            let (cand, _) = search(&c, start.clone(), m, true, restarts);
            let sd = c.seed(&c.standings(&cand));
            if sd < bs {
                bs = sd;
                best = cand;
            }
        }
        let (fin, _) = search(&c, best, Metric::SeedSafeFar, false, 4);
        println!(
            "{season},{cutoff},{},{},{bs},{},{},{}",
            a[4],
            c.free.len(),
            c.seed(&c.standings(&fin)),
            fragility(&c, &fin),
            t0.elapsed().as_millis()
        );
        return;
    }
    if std::env::var("MODE").is_ok_and(|m| m == "report") {
        report(&sched, season, s, &a[4], restarts);
        return;
    }
    let games: Vec<G> = sched
        .season(season)
        .expect("season")
        .regular_season()
        .map(|g| G {
            home: Team::from_abbr(&g.home_team).expect("home"),
            away: Team::from_abbr(&g.away_team).expect("away"),
            known: if g.week <= cutoff { g.outcome() } else { None },
        })
        .collect();
    let free: Vec<usize> = games
        .iter()
        .enumerate()
        .filter(|(_, g)| g.known.is_none() && !(lock_own && (g.home == s || g.away == s)))
        .map(|(i, _)| i)
        .collect();
    let own = games
        .iter()
        .enumerate()
        .filter(|(_, g)| g.known.is_none() && (g.home == s || g.away == s))
        .map(|(i, _)| i)
        .collect();
    let c = Ctx {
        games,
        s,
        free,
        own,
        evals: std::cell::Cell::new(0),
    };
    let open = c.games.iter().filter(|g| g.known.is_none()).count();
    println!(
        "# {season} after week {cutoff}, {}: {} games, {open} open, {} searchable",
        a[4],
        c.games.len(),
        c.free.len()
    );

    // truth by trying every set, when small enough
    let mut truth_seed = None;
    if c.free.len() <= 17 {
        let base = greedy(&c, false);
        let mut best = 9;
        for mask in 0u32..(1 << c.free.len()) {
            let mut n = base.clone();
            for (b, &i) in c.free.iter().enumerate() {
                n[i] = mask >> b & 1 == 1;
            }
            best = best.min(c.seed(&c.standings(&n)));
        }
        truth_seed = Some(best);
        println!("# best seed over every possible set: {best}");
    }

    if std::env::var("DEBUG").is_ok() {
        let start = greedy(&c, false);
        let (fin, _) = search(&c, start.clone(), Metric::Seat, true, restarts);
        for (nm, st) in [("greedy", &start), ("seat-best", &fin)] {
            let t = c.standings(st);
            println!(
                "{nm}: seed {} own {:?} two_numbers {:?}",
                c.seed(&t),
                t.record(s),
                two_numbers(&t, s)
            );
            for o in s.conference().teams().filter(|o| *o != s) {
                let (l, sg, g) = tiebreak(&t, s, o);
                println!(
                    "  {} {:?} M={:.2} layer {l} sign {sg} gap {g:.2}",
                    o.abbr(),
                    t.record(o),
                    magic(&t, s, o, true)
                );
            }
            for &i in &c.free {
                let g = &c.games[i];
                println!(
                    "  game {} at {} home_wins={}",
                    g.away.abbr(),
                    g.home.abbr(),
                    st[i]
                );
            }
        }
    }
    println!(
        "greedy,metric,moves,greedy_seed,final_seed,final_sumconf,fragile_games,sets_scored,ms,matches_truth"
    );
    for (gname, sf) in [("conference-first", false)] {
        let start = greedy(&c, sf);
        let gseed = c.seed(&c.standings(&start));
        for m in [Metric::Smooth1, Metric::SeedSafeFar] {
            for (mname, big) in [("single", false), ("all", true)] {
                if !big && std::env::var("BIGONLY").is_ok() {
                    continue;
                }
                c.evals.set(0);
                let t0 = Instant::now();
                let (fin, _) = search(&c, start.clone(), m, big, restarts);
                let ms = t0.elapsed().as_millis();
                let ev = c.evals.get();
                let fseed = c.seed(&c.standings(&fin));
                let sc = cost(&c, &fin, Metric::SumConf);
                let truth = truth_seed.map_or("n/a".to_string(), |t| (t == fseed).to_string());
                println!(
                    "{gname},{m:?},{mname},{gseed},{fseed},{sc},{},{ev},{ms},{truth}",
                    fragility(&c, &fin)
                );
            }
        }
    }
}
```
