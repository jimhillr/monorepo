//! An `eval` whose answer is worked out in Rust: how the website waits for
//! its JavaScript files (`WebDevice`) and the native app for the calls it
//! answers itself (`NativeDevice`).

use dioxus::document::{Eval, EvalError, Evaluator};
use dioxus::signals::Owner;
use serde_json::Value;
use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// Runs `answer` now, whether or not anyone waits for it, as `eval` does.
pub fn later(answer: impl Future<Output = Result<Value, EvalError>> + 'static) -> Eval {
    let owner = Owner::default();
    let shared = Rc::new(RefCell::new(Shared::default()));
    let eval = Eval::new(owner.insert(Box::new(Running(shared.clone())) as Box<dyn Evaluator>));
    shared.borrow_mut().owner = Some(owner);
    start(async move {
        let result = answer.await;
        let mut s = shared.borrow_mut();
        s.result = Some(result);
        if let Some(waker) = s.waker.take() {
            waker.wake();
        } else {
            // Nobody is waiting for the answer: let it go.
            let owner = s.owner.take();
            drop(s);
            drop(owner);
        }
    });
    eval
}

/// Runs `task` to its end, even once the page that asked has closed.
fn start(task: impl Future<Output = ()> + 'static) {
    #[cfg(target_arch = "wasm32")]
    wasm_bindgen_futures::spawn_local(task);
    #[cfg(not(target_arch = "wasm32"))]
    dioxus::core::spawn_forever(task);
}

/// One call's answer, and who waits for it.
#[derive(Default)]
struct Shared {
    result: Option<Result<Value, EvalError>>,
    waker: Option<Waker>,
    /// Keeps the [`Running`] alive until its answer is read.
    owner: Option<Owner>,
}

struct Running(Rc<RefCell<Shared>>);

impl Evaluator for Running {
    fn send(&self, _: Value) -> Result<(), EvalError> {
        Err(EvalError::Unsupported)
    }

    fn poll_recv(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        Poll::Ready(Err(EvalError::Unsupported))
    }

    fn poll_join(&mut self, cx: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        let mut s = self.0.borrow_mut();
        match s.result.take() {
            Some(result) => {
                // Let go of this evaluator once this poll has returned.
                if let Some(owner) = s.owner.take() {
                    start(async move { drop(owner) });
                }
                Poll::Ready(result)
            }
            None => {
                s.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}
