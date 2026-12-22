//! The device's side of `document::eval`: each script is answered from a
//! table of what the device has saved, and every script is kept.

use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::signals::Owner;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::task::{Context, Poll};

/// What the device answers and what the app asked of it.
#[derive(Default)]
pub struct Storage {
    /// Each script's answer, by the script itself; any other gets none.
    answers: HashMap<String, String>,
    /// Every script the app ran, in order.
    pub ran: Vec<String>,
    /// What keeps each answer alive until the app has read it.
    owners: Vec<Owner>,
}

impl Storage {
    /// A device that answers each script in `answers` with its value.
    pub fn answering(answers: &[(String, String)]) -> Storage {
        Storage {
            answers: answers.iter().cloned().collect(),
            ..Storage::default()
        }
    }
}

/// The `Document` the screen's components see.
pub struct Device(pub Rc<RefCell<Storage>>);

/// One script's answer, ready at once.
struct Answer(Option<String>);

impl Evaluator for Answer {
    fn send(&self, _: serde_json::Value) -> Result<(), EvalError> {
        Err(EvalError::Unsupported)
    }
    fn poll_recv(&mut self, _: &mut Context<'_>) -> Poll<Result<serde_json::Value, EvalError>> {
        Poll::Ready(Err(EvalError::Unsupported))
    }
    fn poll_join(&mut self, _: &mut Context<'_>) -> Poll<Result<serde_json::Value, EvalError>> {
        Poll::Ready(
            self.0
                .clone()
                .map(serde_json::Value::String)
                .ok_or(EvalError::Unsupported),
        )
    }
}

impl Document for Device {
    fn eval(&self, js: String) -> Eval {
        let mut storage = self.0.borrow_mut();
        let answer = storage.answers.get(&js).cloned();
        storage.ran.push(js);
        let owner = Owner::default();
        let eval = Eval::new(owner.insert(Box::new(Answer(answer)) as Box<dyn Evaluator>));
        storage.owners.push(owner);
        eval
    }
}
