//! A screen on the pretend device: render it, press and fill it by its
//! words, read it by role and name, and check what it saved.

use crate::device::{Device, Storage};
use crate::elements::{Element, elements};
use crate::roles::{Named, named};
use dioxus::dioxus_core::{ComponentFunction, Event};
use dioxus::document::Document;
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedKeyboardData,
    SerializedMouseData, set_event_converter,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::str::FromStr;

/// A screen on the pretend device.
///
/// Pressing, picking and typing panic, listing what could be pressed, when
/// nothing on the screen says the words; so does a screen that never
/// settles (50 rounds of renders).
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
        let storage = Rc::new(RefCell::new(Storage::answering(answers)));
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
    /// words (its `aria-label`, `name` and the text inside it) contain
    /// `words`.
    fn fire(&mut self, event: &str, words: &str, data: Box<dyn std::any::Any>) {
        self.fire_at(event, words, |e| e.words().contains(words), data);
    }

    /// Sends `event` to the first element that listens for it and `is` the
    /// one; `says` names it when nothing is.
    fn fire_at(
        &mut self,
        event: &str,
        says: &str,
        is: impl Fn(&Element) -> bool,
        data: Box<dyn std::any::Any>,
    ) {
        let found = elements(&self.dom);
        let targets: Vec<_> = found
            .iter()
            .filter_map(|e| e.id.filter(|_| !e.events.is_empty()).map(|id| (e, id)))
            .collect();
        let Some((_, id)) = targets
            .iter()
            .find(|(e, _)| e.events.contains(&event) && is(e))
        else {
            let all: Vec<_> = targets
                .iter()
                .map(|(e, _)| (&e.events, e.words()))
                .collect();
            panic!("nothing to {event} says {says:?} in {all:?}");
        };
        let data: Event<dyn std::any::Any> =
            Event::new(Rc::new(PlatformEventData::new(data)), true);
        self.dom.runtime().handle_event(event, data, *id);
        self.settle();
    }

    /// Presses the button (or link, or backdrop) that says `words`.
    pub fn click(&mut self, words: &str) {
        self.fire("click", words, Box::new(SerializedMouseData::default()));
    }

    /// Presses `key` (such as `Escape`) on the element that listens for keys
    /// and says `words`. The key goes straight to that element: nothing here
    /// knows where the focus is.
    pub fn press_key(&mut self, words: &str, key: &str) {
        let key = Key::from_str(key).unwrap_or(Key::Unidentified);
        let data = SerializedKeyboardData::new(
            key,
            Code::Unidentified,
            Location::Standard,
            false,
            Modifiers::empty(),
            false,
        );
        self.fire("keydown", words, Box::new(data));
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

    /// Picks the radio button named `name` whose value is `value`: radio
    /// buttons share one name, so [`Screen::pick`] only reaches the first.
    pub fn choose(&mut self, name: &str, value: &str) {
        self.change_input(name, value, value);
    }

    /// Ticks (or unticks) the checkbox named `name` whose value is `value`.
    pub fn tick(&mut self, name: &str, value: &str, ticked: bool) {
        self.change_input(name, value, &ticked.to_string());
    }

    /// Sends a change to the input with this `name` and `value`; the app
    /// reads `now` from it.
    fn change_input(&mut self, name: &str, value: &str, now: &str) {
        self.fire_at(
            "change",
            &format!("{name}={value}"),
            |e| e.attr("name") == Some(name) && e.attr("value") == Some(value),
            Box::new(SerializedFormData::new(now.to_string(), Vec::new())),
        );
    }

    /// Types `value` into the field named `name`.
    pub fn type_in(&mut self, name: &str, value: &str) {
        let data = SerializedFormData::new(value.to_string(), Vec::new());
        self.fire("input", name, Box::new(data));
    }

    /// The screen as HTML.
    #[must_use]
    pub fn html(&self) -> String {
        dioxus_ssr::render(&self.dom)
    }

    /// Every element with a role, by role and accessible name, in page
    /// order, as Playwright's `getByRole` sees them.
    #[must_use]
    pub fn roles(&self) -> Vec<Named> {
        named(&elements(&self.dom))
    }

    /// Whether there is a `role` whose name holds `name` (case and
    /// spacing ignored), like `getByRole(role, { name })`.
    #[must_use]
    pub fn has_role(&self, role: &str, name: &str) -> bool {
        self.roles().iter().any(|n| n.is(role, name))
    }

    /// Asserts there is a `role` named `name`.
    ///
    /// # Panics
    ///
    /// When there is none, listing every role and name on the screen.
    pub fn assert_role(&self, role: &str, name: &str) {
        let roles = self.roles();
        assert!(
            roles.iter().any(|n| n.is(role, name)),
            "no {role} named {name:?} in {}",
            roles
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    /// Whether the app has run `js`.
    #[must_use]
    pub fn ran(&self, js: &str) -> bool {
        self.storage.borrow().ran.iter().any(|r| r == js)
    }

    /// Whether the app has run a script containing `part`.
    #[must_use]
    pub fn ran_containing(&self, part: &str) -> bool {
        self.storage.borrow().ran.iter().any(|r| r.contains(part))
    }

    /// Every script the app has run, in order.
    #[must_use]
    pub fn scripts(&self) -> Vec<String> {
        self.storage.borrow().ran.clone()
    }
}

/// Asserts `html` has every one of `parts`.
///
/// # Panics
///
/// When one is missing, naming the first.
pub fn assert_has(html: &str, parts: &[&str]) {
    for part in parts {
        assert!(html.contains(part), "no {part:?} in {html}");
    }
}
