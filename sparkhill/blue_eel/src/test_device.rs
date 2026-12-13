//! A pretend device for tests: the app's components run in a `VirtualDom`
//! with no browser, its JavaScript answered from a table of what the device
//! has saved, and its buttons pressed as a learner would. Each script the
//! app runs is kept, to check what it saved.

use crate::test_targets::targets;
use dioxus::dioxus_core::{ComponentFunction, Event};
use dioxus::document::{Document, Eval, EvalError, Evaluator};
use dioxus::html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedMouseData,
    set_event_converter,
};
use dioxus::prelude::*;
use dioxus::signals::Owner;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::task::{Context, Poll};

/// What the device answers and what the app asked of it.
#[derive(Default)]
struct Storage {
    /// Each script's answer, by the script itself; any other gets none.
    answers: HashMap<String, String>,
    /// Every script the app ran, in order.
    ran: Vec<String>,
    /// What keeps each answer alive until the app has read it.
    owners: Vec<Owner>,
}

struct Device(Rc<RefCell<Storage>>);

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

/// An app screen on the pretend device.
pub struct Screen {
    dom: VirtualDom,
    storage: Rc<RefCell<Storage>>,
}

impl Screen {
    /// Shows `root` with `props` on a device that answers each script in
    /// `answers` with its value, and runs everything it starts.
    pub fn new<P: Clone + 'static, M: 'static>(
        root: impl ComponentFunction<P, M>,
        props: P,
        answers: &[(String, String)],
    ) -> Screen {
        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let storage = Rc::new(RefCell::new(Storage {
            answers: answers.iter().cloned().collect(),
            ..Storage::default()
        }));
        let dom = VirtualDom::new_with_props(root, props);
        dom.provide_root_context(Rc::new(Device(storage.clone())) as Rc<dyn Document>);
        let mut screen = Screen { dom, storage };
        screen.dom.rebuild_in_place();
        screen.settle();
        screen
    }

    /// Runs the tasks, effects and renders that are waiting, until none are.
    fn settle(&mut self) {
        for _ in 0..50 {
            self.dom.process_events();
            if self.dom.render_immediate_to_vec().edits.is_empty() {
                return;
            }
        }
        panic!("the screen never settled");
    }

    /// Sends `event` to the first element that listens for it and whose
    /// words (its text, `aria-label` or `name`) contain `words`.
    fn fire(&mut self, event: &str, words: &str, data: Box<dyn std::any::Any>) {
        let found = targets(&self.dom);
        let Some(target) = found
            .iter()
            .find(|t| t.events.contains(&event) && t.words.contains(words))
        else {
            let all: Vec<_> = found.iter().map(|t| (&t.events, &t.words)).collect();
            panic!("nothing to {event} says {words:?} in {all:?}");
        };
        let data: Event<dyn std::any::Any> =
            Event::new(Rc::new(PlatformEventData::new(data)), true);
        self.dom.runtime().handle_event(event, data, target.id);
        self.settle();
    }

    /// Presses the button (or link, or backdrop) that says `words`.
    pub fn click(&mut self, words: &str) {
        self.fire("click", words, Box::new(SerializedMouseData::default()));
    }

    /// Submits the form that holds `words`.
    pub fn submit(&mut self, words: &str) {
        let data = SerializedFormData::new(String::new(), Vec::new());
        self.fire("submit", words, Box::new(data));
    }

    /// Picks `value` in the select named `name`.
    pub fn pick(&mut self, name: &str, value: &str) {
        let data = SerializedFormData::new(value.to_string(), Vec::new());
        self.fire("change", name, Box::new(data));
    }

    /// Types `value` into the field named `name`.
    pub fn type_in(&mut self, name: &str, value: &str) {
        let data = SerializedFormData::new(value.to_string(), Vec::new());
        self.fire("input", name, Box::new(data));
    }

    /// The screen as HTML.
    pub fn html(&self) -> String {
        dioxus_ssr::render(&self.dom)
    }

    /// Whether the app has run `js`.
    pub fn ran(&self, js: &str) -> bool {
        self.storage.borrow().ran.iter().any(|r| r == js)
    }

    /// Whether the app has run a script containing `part`.
    pub fn ran_containing(&self, part: &str) -> bool {
        self.storage.borrow().ran.iter().any(|r| r.contains(part))
    }
}

/// The whole app (header, menu and the page) opened at `path`.
#[component]
pub fn AppAt(path: String) -> Element {
    use_hook(|| {
        dioxus::history::provide_history_context(Rc::new(crate::query_history::QueryKeeping(
            Rc::new(dioxus::history::MemoryHistory::with_initial_path(&path)),
        )));
    });
    rsx! { crate::Router::<crate::Route> {} }
}

/// The app opened at `path` on a device that answers `answers`.
pub fn app_at(path: &str, answers: &[(String, String)]) -> Screen {
    Screen::new(
        AppAt,
        AppAtProps {
            path: path.to_string(),
        },
        answers,
    )
}

/// Asserts `html` has every one of `parts`, naming the first one missing.
pub fn assert_has(html: &str, parts: &[&str]) {
    for part in parts {
        assert!(html.contains(part), "no {part:?} in {html}");
    }
}
