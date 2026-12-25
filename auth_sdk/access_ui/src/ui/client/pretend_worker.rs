//! The app's Worker for the tests: it answers each call from a list and
//! keeps what the page sent. Each test runs on its own thread, so each has
//! its own Worker.

use std::cell::RefCell;
use std::collections::VecDeque;

use serde::Serialize;

type Answer = Result<(u16, String), String>;

/// One call the page made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub url: String,
    pub token: String,
    /// `None` for a `GET`.
    pub body: Option<String>,
}

thread_local! {
    static ANSWERS: RefCell<VecDeque<Answer>> = const { RefCell::new(VecDeque::new()) };
    static CALLS: RefCell<Vec<Call>> = const { RefCell::new(Vec::new()) };
}

/// Answers a later call with `status` and `body` as JSON.
pub fn will_answer(status: u16, body: &impl Serialize) {
    let body = serde_json::to_string(body).unwrap();
    ANSWERS.with_borrow_mut(|a| a.push_back(Ok((status, body))));
}

/// A later call never reaches the Worker, and the page is told `error`.
pub fn will_be_down(error: &str) {
    ANSWERS.with_borrow_mut(|a| a.push_back(Err(error.to_owned())));
}

/// Every call so far, in order.
pub fn calls() -> Vec<Call> {
    CALLS.with_borrow(Clone::clone)
}

/// What the page sent last, as JSON.
pub fn last_sent() -> serde_json::Value {
    let last = calls().pop().expect("the page called the Worker");
    serde_json::from_str(&last.body.expect("the last call was a POST")).unwrap()
}

/// `client::send`, in tests.
pub fn send(url: &str, token: &str, body: Option<String>) -> Answer {
    CALLS.with_borrow_mut(|c| {
        c.push(Call {
            url: url.to_owned(),
            token: token.to_owned(),
            body,
        });
    });
    let answer = ANSWERS.with_borrow_mut(VecDeque::pop_front);
    answer.expect("one more call than the test has answers for")
}
