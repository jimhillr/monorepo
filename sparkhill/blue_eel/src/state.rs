use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Letter and word sequences matching blue.eel.education
pub const DEFAULT_LETTER_SEQUENCES: &[&[&str]] = &[
    &["b", "c", "d", "f"],
    &["g", "h", "l", "r", "s", "t"],
    &["a", "e", "i", "o", "u"],
    &["v", "m", "n", "p"],
    &["j", "k", "w"],
    &["q", "w", "x", "y", "z"],
];

pub const DEFAULT_WORD_SEQUENCES: &[&[&str]] = &[&["hi", "have", "fun"]];

/// Capital letters, after the words. The live app has a recorded pattern for
/// every capital; these groups go from straight strokes to curves.
pub const DEFAULT_CAPITAL_SEQUENCES: &[&[&str]] = &[
    &["L", "T", "I", "H", "E", "F"],
    &["A", "V", "W", "M", "N"],
    &["K", "X", "Y", "Z"],
    &["C", "O", "Q", "G", "S"],
    &["D", "P", "B", "R", "J", "U"],
];

pub const RETRY_LIMIT: usize = 3;
pub const STABILIZE_COUNT: usize = 3;
pub const REINTRODUCE_COUNT: usize = 8;

/// The level that follows `level`, or `None` after the last one.
pub fn next_level(level: &str) -> Option<&'static str> {
    match level {
        "letter" => Some("word"),
        "word" => Some("capital"),
        _ => None,
    }
}

/// The expressions a `?practice=b,c` query asks to practise, in order and
/// without repeats, or `None` when it names none the app has patterns for.
/// It lets a link (or a test) practise a few chosen letters or words instead
/// of the whole level. Anything that isn't letters a to z or A to Z is
/// ignored, as are letters without a pattern.
pub fn practice_from_query(query: &str) -> Option<Vec<String>> {
    let value = query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("practice="))?;
    let value = value.replace("%2C", ",").replace("%2c", ",");
    let expressions = known_expressions(value.split(','));
    (!expressions.is_empty()).then_some(expressions)
}

/// The `candidates` the app has patterns for (letters a to z and A to Z
/// only), trimmed, in order and without repeats.
pub fn known_expressions<'a>(candidates: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut expressions: Vec<String> = Vec::new();
    for expr in candidates {
        let expr = expr.trim();
        let known = !expr.is_empty()
            && expr.chars().all(|c| c.is_ascii_alphabetic())
            && sparkhill_tracing::patterns::patterns_json(expr).is_some();
        if known && !expressions.iter().any(|e| e == expr) {
            expressions.push(expr.to_string());
        }
    }
    expressions
}

/// Phase of the practice session for a single expression
#[derive(Clone, Debug, PartialEq)]
pub enum PracticePhase {
    /// Before the session begins
    Start,
    /// Letter demonstration is playing
    Watching,
    /// User is actively tracing
    Drawing,
    /// No more expressions in this batch
    BatchComplete,
}

/// History for a single expression
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExpressionHistory {
    pub attempts: usize,
    pub total_attempts: usize,
    pub single_attempt_successes: usize,
    pub total_single_attempt_successes: usize,
    pub success: bool,
}

/// Application state for the practice session. It is saved as JSON for
/// each learner (`progress.rs`).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppState {
    pub expression: Option<String>,
    pub active_queue: Vec<String>,
    pub stable_queue: Vec<String>,
    pub pending_queue: Vec<Vec<String>>,
    pub history: HashMap<String, ExpressionHistory>,
    pub retry_limit: usize,
    pub stabilize_count: usize,
    pub reintroduce_count: usize,
    pub consecutive_fails: usize,
    pub stale_fails: usize,
}

impl AppState {
    pub fn new(level: &str) -> Self {
        let groups = match level {
            "word" => DEFAULT_WORD_SEQUENCES,
            "capital" => DEFAULT_CAPITAL_SEQUENCES,
            _ => DEFAULT_LETTER_SEQUENCES,
        };
        let sequences = groups
            .iter()
            .map(|group| group.iter().map(|s| s.to_string()).collect())
            .collect();

        Self {
            expression: None,
            active_queue: Vec::new(),
            stable_queue: Vec::new(),
            pending_queue: sequences,
            history: HashMap::new(),
            retry_limit: RETRY_LIMIT,
            stabilize_count: STABILIZE_COUNT,
            reintroduce_count: REINTRODUCE_COUNT,
            consecutive_fails: 0,
            stale_fails: 0,
        }
    }

    /// Practise only `expressions`, as one batch, instead of the level's
    /// sequences. Call it before `start_practice`.
    pub fn practise_only(&mut self, expressions: Vec<String>) {
        self.pending_queue = vec![expressions];
    }

    /// Activate the next batch from the pending queue. An expression can be
    /// in two groups (`w` is), so one that is already stable leaves the
    /// stable queue to be practised again, and none is queued twice.
    pub fn activate_next_batch(&mut self) {
        if let Some(batch) = self.pending_queue.first().cloned() {
            self.pending_queue.remove(0);
            for expr in batch {
                self.stable_queue.retain(|e| e != &expr);
                if !self.active_queue.contains(&expr) {
                    self.active_queue.push(expr);
                }
            }
        }
    }

    /// Move to the next expression in the active queue
    pub fn next_expression(&mut self) {
        if self.active_queue.is_empty() {
            self.activate_expressions();
        }
        if self.active_queue.is_empty() {
            self.expression = None;
        } else {
            let expr = self.active_queue.remove(0);
            self.expression = Some(expr.clone());
            self.active_queue.push(expr);
        }
    }

    /// Open the next batch, bringing back up to `reintroduce_count` stable
    /// expressions to review alongside it. Once every batch has been opened
    /// and stabilized nothing comes back, so the level ends.
    pub fn activate_expressions(&mut self) {
        if self.pending_queue.is_empty() {
            return;
        }
        self.activate_next_batch();
        let reintro_count = self.reintroduce_count.min(self.stable_queue.len());
        for _ in 0..reintro_count {
            if let Some(expr) = self.stable_queue.first().cloned() {
                self.stable_queue.remove(0);
                self.active_queue.push(expr);
            }
        }
    }

    /// Start the practice session
    pub fn start_practice(&mut self) {
        self.active_queue.clear();
        self.stable_queue.clear();
        self.history.clear();
        self.consecutive_fails = 0;
        self.stale_fails = 0;
        self.activate_expressions();
        self.next_expression();
    }

    /// Record an attempt for the current expression
    pub fn record_attempt(&mut self, success: bool) {
        if let Some(expr) = self.expression.clone() {
            let history = self.history.entry(expr.clone()).or_default();
            history.attempts += 1;
            history.total_attempts += 1;

            if success {
                history.success = true;
                self.consecutive_fails = 0;
                if history.attempts == 1 {
                    history.single_attempt_successes += 1;
                    history.total_single_attempt_successes += 1;
                }
                // Count the next time this expression comes up afresh.
                history.attempts = 0;
                // Stabilize if enough single-attempt successes
                if history.single_attempt_successes >= self.stabilize_count {
                    // Remove from active queue and add to stable
                    self.active_queue.retain(|e| e != &expr);
                    self.stable_queue.push(expr);
                }
                self.next_expression();
            } else if history.attempts >= self.retry_limit {
                self.consecutive_fails += 1;
                history.attempts = 0;
                self.next_expression();
            }
        }
    }

    /// Whether the level is done: every batch has been opened and every
    /// expression in it has stabilized, so nothing is left to practise.
    pub fn is_complete(&self) -> bool {
        self.expression.is_none() && self.active_queue.is_empty() && self.pending_queue.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempts(state: &AppState, expr: &str) -> usize {
        state.history.get(expr).map_or(0, |h| h.attempts)
    }

    #[test]
    fn a_miss_keeps_the_letter_until_the_retry_limit() {
        let mut state = AppState::new("letter");
        state.start_practice();
        assert_eq!(state.expression.as_deref(), Some("b"));
        for tries in 1..RETRY_LIMIT {
            state.record_attempt(false);
            assert_eq!(state.expression.as_deref(), Some("b"));
            assert_eq!(attempts(&state, "b"), tries);
        }
        state.record_attempt(false);
        assert_eq!(state.expression.as_deref(), Some("c"));
        assert_eq!(attempts(&state, "b"), 0);
        assert_eq!(state.consecutive_fails, 1);
    }

    #[test]
    fn a_success_moves_on_and_counts_afresh_next_time() {
        let mut state = AppState::new("letter");
        state.start_practice();
        state.record_attempt(true);
        assert_eq!(state.expression.as_deref(), Some("c"));
        assert_eq!(attempts(&state, "b"), 0);
        assert_eq!(state.history["b"].single_attempt_successes, 1);
    }

    #[test]
    fn letters_traced_right_first_time_stabilize_and_open_the_next_batch() {
        let mut state = AppState::new("letter");
        state.start_practice();
        let mut steps = 0;
        while !state.pending_queue.is_empty() {
            state.record_attempt(true);
            steps += 1;
            assert!(steps < 1_000, "the next batch never opens");
        }
        assert!(state.history["b"].single_attempt_successes >= STABILIZE_COUNT);
    }

    #[test]
    fn a_missed_letter_returns_later_in_the_batch() {
        let mut state = AppState::new("letter");
        state.start_practice();
        for _ in 0..RETRY_LIMIT {
            state.record_attempt(false);
        }
        assert_eq!(state.expression.as_deref(), Some("c"));
        let mut seen = Vec::new();
        while state.expression.as_deref() != Some("b") {
            seen.push(state.expression.clone().unwrap_or_default());
            state.record_attempt(true);
            assert!(seen.len() < 10, "b never came back: {seen:?}");
        }
        assert_eq!(seen, ["c", "d", "f"]);
    }

    #[test]
    fn letters_come_in_blue_eels_groups_starting_b_c_d_f() {
        assert_eq!(DEFAULT_LETTER_SEQUENCES[0], ["b", "c", "d", "f"]);
        let mut state = AppState::new("letter");
        state.start_practice();
        let mut first = Vec::new();
        for _ in 0..4 {
            first.push(state.expression.clone().unwrap_or_default());
            state.record_attempt(true);
        }
        assert_eq!(first, ["b", "c", "d", "f"]);
    }

    #[test]
    fn every_letter_of_a_group_is_traced_right_first_time_three_times_before_the_next() {
        let mut state = AppState::new("letter");
        state.start_practice();
        let mut shown = Vec::new();
        while state.pending_queue.len() == DEFAULT_LETTER_SEQUENCES.len() - 1 {
            shown.push(state.expression.clone().unwrap_or_default());
            state.record_attempt(true);
            assert!(shown.len() < 100, "the next group never opens");
        }
        for letter in DEFAULT_LETTER_SEQUENCES[0] {
            assert_eq!(
                shown.iter().filter(|e| e == letter).count(),
                STABILIZE_COUNT,
                "{letter}"
            );
            assert_eq!(
                state.history[*letter].single_attempt_successes,
                STABILIZE_COUNT
            );
        }
        assert_eq!(shown.len(), 4 * STABILIZE_COUNT);
    }

    /// Trace every expression right first time until the level ends.
    fn finish_level(state: &mut AppState) -> usize {
        state.start_practice();
        let mut steps = 0;
        while !state.is_complete() {
            state.record_attempt(true);
            steps += 1;
            assert!(steps < 1_000, "the level never ends");
        }
        steps
    }

    #[test]
    fn the_letter_level_ends_once_every_letter_is_stable() {
        let mut state = AppState::new("letter");
        finish_level(&mut state);
        assert!(state.pending_queue.is_empty());
        assert!(state.active_queue.is_empty());
        assert_eq!(state.expression, None);
        for group in DEFAULT_LETTER_SEQUENCES {
            for letter in *group {
                assert!(
                    state.stable_queue.iter().any(|e| e == letter),
                    "{letter} is not stable"
                );
            }
        }
    }

    #[test]
    fn the_word_level_ends_once_every_word_is_stable() {
        let mut state = AppState::new("word");
        let steps = finish_level(&mut state);
        assert_eq!(steps, DEFAULT_WORD_SEQUENCES[0].len() * STABILIZE_COUNT);
    }

    #[test]
    fn the_capital_level_ends_once_every_capital_is_stable() {
        let mut state = AppState::new("capital");
        assert_eq!(state.pending_queue[0][0], "L");
        finish_level(&mut state);
        for group in DEFAULT_CAPITAL_SEQUENCES {
            for letter in *group {
                assert!(
                    state.stable_queue.iter().any(|e| e == letter),
                    "{letter} is not stable"
                );
            }
        }
    }

    #[test]
    fn every_capital_is_practised_once() {
        let mut capitals: Vec<&str> = DEFAULT_CAPITAL_SEQUENCES.concat();
        capitals.sort_unstable();
        let all: Vec<String> = ('A'..='Z').map(|c| c.to_string()).collect();
        assert_eq!(capitals, all);
    }

    #[test]
    fn levels_go_letters_words_capitals() {
        assert_eq!(next_level("letter"), Some("word"));
        assert_eq!(next_level("word"), Some("capital"));
        assert_eq!(next_level("capital"), None);
    }

    #[test]
    fn misses_alone_never_end_a_level() {
        let mut state = AppState::new("letter");
        state.start_practice();
        for _ in 0..RETRY_LIMIT * 50 {
            state.record_attempt(false);
        }
        assert!(!state.is_complete());
    }

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_practice_query_names_the_expressions_in_order() {
        assert_eq!(
            practice_from_query("?practice=b,c"),
            Some(strings(&["b", "c"]))
        );
        assert_eq!(
            practice_from_query("?x=1&practice=hi%2Cfun"),
            Some(strings(&["hi", "fun"]))
        );
    }

    #[test]
    fn a_practice_query_drops_unknown_and_repeated_expressions() {
        assert_eq!(
            practice_from_query("?practice=B, b,3,,é,<x>,c,b,B"),
            Some(strings(&["B", "b", "c"]))
        );
    }

    #[test]
    fn no_practice_query_means_the_whole_level() {
        assert_eq!(practice_from_query(""), None);
        assert_eq!(practice_from_query("?other=b"), None);
        assert_eq!(practice_from_query("?practice="), None);
        assert_eq!(practice_from_query("?practice=1,!"), None);
    }

    #[test]
    fn practising_only_some_letters_ends_once_they_are_stable() {
        let mut state = AppState::new("letter");
        state.practise_only(strings(&["b"]));
        let steps = finish_level(&mut state);
        assert_eq!(steps, STABILIZE_COUNT);
        assert_eq!(state.stable_queue, strings(&["b"]));
    }

    /// Trace the current expression right first time until `done` holds.
    fn succeed_until(state: &mut AppState, done: impl Fn(&AppState) -> bool) {
        let mut steps = 0;
        while !done(state) {
            state.record_attempt(true);
            steps += 1;
            assert!(steps < 1_000, "never got there");
        }
    }

    #[test]
    fn opening_a_batch_brings_back_the_stable_letters_to_review() {
        let mut state = AppState::new("letter");
        state.start_practice();
        succeed_until(&mut state, |s| s.pending_queue.len() < 5);
        // The second group, then all four letters of the first coming back.
        let mut expected = strings(DEFAULT_LETTER_SEQUENCES[1]);
        expected.extend(strings(DEFAULT_LETTER_SEQUENCES[0]));
        let mut queued = state.active_queue.clone();
        queued.sort();
        expected.sort();
        assert_eq!(queued, expected);
        assert!(state.stable_queue.is_empty());
    }

    #[test]
    fn at_most_reintroduce_count_stable_letters_come_back_oldest_first() {
        let mut state = AppState::new("letter");
        let stable = strings(&["b", "c", "d", "f", "g", "h", "l", "r", "s", "t"]);
        state.stable_queue = stable.clone();
        state.pending_queue = vec![strings(&["a"])];
        state.activate_expressions();
        let mut expected = strings(&["a"]);
        expected.extend_from_slice(&stable[..REINTRODUCE_COUNT]);
        assert_eq!(state.active_queue, expected);
        assert_eq!(state.stable_queue, stable[REINTRODUCE_COUNT..]);
    }

    #[test]
    fn a_letter_back_for_review_is_stable_again_after_one_good_tracing() {
        let mut state = AppState::new("letter");
        state.start_practice();
        succeed_until(&mut state, |s| s.pending_queue.len() < 5);
        succeed_until(&mut state, |s| s.expression.as_deref() == Some("b"));
        state.record_attempt(true);
        assert!(!state.active_queue.contains(&"b".to_string()));
        assert_eq!(state.stable_queue, strings(&["b"]));
    }

    #[test]
    fn stable_letters_never_come_back_once_every_batch_is_open() {
        let mut state = AppState::new("letter");
        state.practise_only(strings(&["b", "c"]));
        state.start_practice();
        succeed_until(&mut state, |s| s.stable_queue.len() == 1);
        state.activate_expressions();
        assert_eq!(state.stable_queue.len(), 1);
    }

    #[test]
    fn consecutive_fails_counts_letters_missed_in_a_row_until_a_success() {
        let mut state = AppState::new("letter");
        state.start_practice();
        for _ in 0..2 * RETRY_LIMIT {
            state.record_attempt(false);
        }
        assert_eq!(state.consecutive_fails, 2);
        state.record_attempt(false);
        assert_eq!(state.consecutive_fails, 2, "a single miss is not a fail");
        state.record_attempt(true);
        assert_eq!(state.consecutive_fails, 0);
    }

    #[test]
    fn starting_practice_clears_the_last_session() {
        let mut state = AppState::new("letter");
        state.start_practice();
        for _ in 0..RETRY_LIMIT {
            state.record_attempt(false);
        }
        state.record_attempt(true);
        state.start_practice();
        assert_eq!(state.consecutive_fails, 0);
        assert!(state.history.is_empty());
        assert!(state.stable_queue.is_empty());
    }

    #[test]
    fn w_is_practised_in_both_its_groups_but_queued_once() {
        let mut state = AppState::new("letter");
        state.start_practice();
        // Open the last group, which repeats `w` from the one before.
        succeed_until(&mut state, |s| s.pending_queue.is_empty());
        let w = "w".to_string();
        let count = |queue: &[String]| queue.iter().filter(|e| **e == w).count();
        assert_eq!(count(&state.active_queue), 1);
        assert_eq!(count(&state.stable_queue), 0);
        finish_level_from_here(&mut state);
        assert_eq!(count(&state.stable_queue), 1);
        let letters: usize = DEFAULT_LETTER_SEQUENCES.iter().map(|g| g.len()).sum();
        assert_eq!(state.stable_queue.len(), letters - 1);
    }

    fn finish_level_from_here(state: &mut AppState) {
        succeed_until(state, AppState::is_complete);
    }

    #[test]
    fn a_level_is_not_complete_before_it_starts() {
        assert!(!AppState::new("letter").is_complete());
    }
}
