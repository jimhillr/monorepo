//! What one division shows the rest of the sum, packed into small numbers
//! so that finishes that look the same from outside add up in one place.
//!
//! Everything here is about one number of wins, the one our team ends on.
//! A team is **level** when it ends on exactly that many.

/// A level team: its place in its division and its wins in the conference.
/// Six bits.
pub fn named(place: usize, conference: u8) -> u8 {
    place as u8 | conference << 2
}

pub fn place(named: u8) -> usize {
    usize::from(named & 3)
}

pub fn conference(named: u8) -> u8 {
    named >> 2
}

/// A division's winner, seen by a division winner on our team's wins: a
/// level team ([`named`]), or one of these.
pub mod head {
    /// It has more wins.
    pub const ABOVE: u8 = 64;
    /// It has fewer.
    pub const BELOW: u8 = 65;
    /// It is level, and which team it is hangs on a step we don't work out.
    pub const OPEN: u8 = 66;
    /// One more than the biggest value.
    pub const SIZE: usize = 67;
}

/// The next team of a division in line for a wild card: a level team
/// ([`named`]), or one of these.
pub mod next {
    /// No level team is in line.
    pub const NONE: u8 = 64;
    /// One is, and which hangs on a step we don't work out.
    pub const UNKNOWN: u8 = 65;
}

/// A division, seen by a team in line for a wild card: how many of its
/// teams are in line with more wins (at most 3 are kept), the first level
/// team in line, and whether another level team is in line behind it.
pub fn wild(ahead: usize, next: u8, more: bool) -> u16 {
    u16::from(next) | u16::from(more) << 7 | (ahead.min(3) as u16) << 8
}

pub fn wild_next(wild: u16) -> u8 {
    (wild & 127) as u8
}

pub fn wild_more(wild: u16) -> bool {
    wild >> 7 & 1 == 1
}

pub fn wild_ahead(wild: u16) -> usize {
    usize::from(wild >> 8)
}

/// One more than the biggest [`wild`].
pub const WILDS: usize = 1 << 10;

/// Our team's place in its own division.
pub mod own {
    /// Its place hangs on a step we don't work out.
    pub const LOOSE: u32 = u32::MAX;
    const WINNER: u32 = 1 << 30;

    /// It wins the division, with this many wins in the conference.
    pub fn winner(conference: u8) -> u32 {
        WINNER | u32::from(conference)
    }

    /// It is in line for a wild card behind `ahead` teams with more wins
    /// and the level teams `before`, in order.
    pub fn wild(ahead: usize, before: &[u8], conference: u8) -> u32 {
        let mut code = u32::from(conference) | (ahead.min(3) as u32) << 4;
        code |= (before.len() as u32) << 6;
        for (index, &named) in before.iter().enumerate() {
            code |= u32::from(named) << (8 + 6 * index);
        }
        code
    }

    pub fn is_winner(code: u32) -> bool {
        code & WINNER != 0
    }

    pub fn conference(code: u32) -> u8 {
        (code & 15) as u8
    }

    pub fn ahead(code: u32) -> usize {
        (code >> 4 & 3) as usize
    }

    /// The level teams before ours, and how many.
    pub fn before(code: u32) -> ([u8; 3], usize) {
        let count = (code >> 6 & 3) as usize;
        let mut before = [0; 3];
        for (index, named) in before.iter_mut().enumerate().take(count) {
            *named = (code >> (8 + 6 * index) & 63) as u8;
        }
        (before, count)
    }
}
