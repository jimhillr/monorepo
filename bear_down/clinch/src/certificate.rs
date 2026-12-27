//! A certificate: the proof the search hands over with a claim about every
//! finish (decision 0026, point 5). It is a tree. Each step names the
//! lemma that allows it, and the checker tests that lemma's condition.

use bear_down_core::{Outcome, Team};

/// One step of a proof that every finish a claim covers has its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// The team's own game is set to its worst result for a "clinched"
    /// claim, its best for "out of reach".
    Own {
        /// The game's place in `Field::left`.
        game: usize,
        result: Outcome,
        then: Box<Node>,
    },
    /// Each result of one game is covered below, in the order of
    /// [`crate::rules::OUTCOMES`]. A result the claim rules out has no
    /// branch.
    Split {
        /// The game's place in `Field::left`.
        game: usize,
        branches: [Option<Box<Node>>; 3],
    },
    /// Where a branch ends.
    Leaf(Leaf),
}

/// Why a branch needs no more splits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leaf {
    /// Records alone decide it: every rival that matters is apart.
    Records,
    /// Every team that can finish level with ours has all its games
    /// fixed, and no tie ours is in goes past conference record.
    Settled,
    /// As [`Leaf::Settled`], but ties go on to strength of victory or of
    /// schedule, and each comes out the same way in every finish: the exact
    /// range of its margin stays on one side of zero.
    Margin,
    /// In a claim about pairs of finishes: the game's result reaches none
    /// of the teams that can finish level with ours.
    Untouched,
    /// In a claim about pairs of finishes: the two differ only in a strength
    /// margin, and it moves the right way or not at all.
    Shift,
    /// In a claim about pairs of finishes: it is the team's own game.
    OwnGame,
    /// No finish here keeps the claim's own condition: this team already
    /// has more than the claim lets it finish on.
    Capped(Team),
}

/// The fact that makes a step sound, as decision 0026 numbers them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lemma {
    /// Records come first.
    One,
    /// Depth 2 is local, and with it Theorem A for the games left open.
    Two,
    /// Strength margins are sums, one term for each game left.
    Three,
    /// A team's own better result never hurts.
    Five,
    /// Which games can matter.
    TheoremA,
    /// Every result the claim allows has a branch.
    Cover,
    /// The claim says nothing about finishes outside its condition.
    Condition,
}

impl Lemma {
    /// As the decision names it.
    pub fn name(self) -> &'static str {
        match self {
            Lemma::One => "Lemma 1, records come first",
            Lemma::Two => "Lemma 2, depth 2 is local",
            Lemma::Three => "Lemma 3, strength margins are sums",
            Lemma::Five => "Lemma 5, a team's own better result never hurts",
            Lemma::TheoremA => "Theorem A, which games can matter",
            Lemma::Cover => "every result has a branch",
            Lemma::Condition => "outside the claim's condition",
        }
    }
}

impl Node {
    /// The lemma this step rests on.
    pub fn lemma(&self) -> Lemma {
        match self {
            Node::Own { .. } => Lemma::Five,
            Node::Split { .. } => Lemma::Cover,
            Node::Leaf(Leaf::Records) => Lemma::One,
            Node::Leaf(Leaf::Settled) => Lemma::Two,
            Node::Leaf(Leaf::Margin | Leaf::Shift) => Lemma::Three,
            Node::Leaf(Leaf::Untouched) => Lemma::TheoremA,
            Node::Leaf(Leaf::OwnGame) => Lemma::Five,
            Node::Leaf(Leaf::Capped(_)) => Lemma::Condition,
        }
    }
}

/// How big a certificate is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Size {
    /// Every step, leaves included.
    pub nodes: u32,
    /// The games it had to split on.
    pub splits: u32,
    /// Where its branches end.
    pub leaves: u32,
}

impl Size {
    /// Both together.
    pub fn plus(self, other: Size) -> Size {
        Size {
            nodes: self.nodes + other.nodes,
            splits: self.splits + other.splits,
            leaves: self.leaves + other.leaves,
        }
    }
}
