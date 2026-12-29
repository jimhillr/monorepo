//! Listening to the reader's hands and keys, and moving the book.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::{Function, Promise, Reflect};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{EventTarget, HtmlElement, KeyboardEvent, PointerEvent, Window};

use crate::stage::Stage;
use crate::turn::{self, Direction, Layout};

/// How the version picker names a page. It isn't `#page-`, because the browser
/// would scroll down to that page, past the title and the picker.
const FROM_PICKER: &str = "#from-";

/// How long a whole page turn takes, in milliseconds.
const TURN_MS: f64 = 650.0;

/// A turn being finished, or falling back, by itself.
struct Glide {
    base: usize,
    from: f64,
    to: f64,
    /// When it began; none until its first frame.
    began: Option<f64>,
    length: f64,
}

struct Drag {
    pointer: i32,
    x: f64,
    y: f64,
    last: (f64, f64),
    speed: f64,
    /// The way it goes, once it has moved enough to tell.
    going: Option<Direction>,
}

struct Reader {
    window: Window,
    stage: Stage,
    layout: Layout,
    view: usize,
    glide: Option<Glide>,
    drag: Option<Drag>,
    /// Whether a frame is already on its way.
    waiting: bool,
    frame: Option<Closure<dyn FnMut(f64)>>,
}

type Shared = Rc<RefCell<Reader>>;

impl Reader {
    fn matches(&self, query: &str) -> bool {
        let found = self.window.match_media(query);
        found.ok().flatten().is_some_and(|m| m.matches())
    }

    fn layout_now(&self) -> Layout {
        if self.matches("(min-width: 50rem), (orientation: landscape)") {
            Layout::Spread
        } else {
            Layout::Single
        }
    }

    fn last_view(&self) -> usize {
        self.layout.views(self.stage.len()).saturating_sub(1)
    }

    /// Lie still at `view`.
    fn rest(&mut self, view: usize) {
        self.glide = None;
        self.view = view.min(self.last_view());
        let pages = self.stage.len();
        self.stage.draw(&self.layout.still(self.view, pages));
        self.stage.settle(self.layout, self.view);
        let page = self.layout.first_page(self.view) + 1;
        // The cover needs no place: another version opens there anyway.
        self.stage.point_versions(&if page == 1 {
            String::new()
        } else {
            format!("{FROM_PICKER}{page}")
        });
        if let Ok(history) = self.window.history() {
            let place = format!("#page-{page}");
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(&place));
        }
    }

    /// Change between one page and two when the phone turns or the window
    /// changes, keeping the reader's place.
    fn relayout(&mut self) {
        let layout = self.layout_now();
        if layout != self.layout {
            let page = self.layout.first_page(self.view);
            self.layout = layout;
            self.stage.dress(layout);
            self.rest(layout.view_of(page));
            // The page around the book moved, so bring the book back.
            self.stage.root.scroll_into_view();
        }
    }

    fn can(&self, direction: Direction) -> bool {
        match direction {
            Direction::Forward => self.view < self.last_view(),
            Direction::Back => self.view > 0,
        }
    }

    /// The lower view of a turn, and its progress before it starts.
    fn start_of(&self, direction: Direction) -> (usize, f64) {
        match direction {
            Direction::Forward => (self.view, 0.0),
            Direction::Back => (self.view.saturating_sub(1), 1.0),
        }
    }

    /// Finish a turn from `progress`, or let it fall back.
    fn glide(&mut self, direction: Direction, progress: f64, finish: bool) {
        let (base, start) = self.start_of(direction);
        let to = if finish { 1.0 - start } else { start };
        self.glide = Some(Glide {
            base,
            from: progress,
            to,
            began: None,
            length: TURN_MS * (to - progress).abs().max(0.25),
        });
    }

    /// Settle whatever is still moving, at once.
    fn hurry(&mut self) {
        if let Some(glide) = self.glide.take() {
            self.rest(landing(&glide));
        }
    }

    fn turn(&mut self, direction: Direction) {
        self.hurry();
        if !self.can(direction) {
            return;
        }
        if self.matches("(prefers-reduced-motion: reduce)") {
            let next = match direction {
                Direction::Forward => self.view + 1,
                Direction::Back => self.view - 1,
            };
            self.rest(next);
        } else {
            let (_, start) = self.start_of(direction);
            self.glide(direction, start, true);
        }
    }

    /// One frame of a glide. True while there is more to come.
    fn step(&mut self, now: f64) -> bool {
        let Some(glide) = &mut self.glide else {
            return false;
        };
        let began = *glide.began.get_or_insert(now);
        let t = (now - began) / glide.length;
        if t >= 1.0 {
            let view = landing(glide);
            self.rest(view);
            return false;
        }
        let progress = glide.from + (glide.to - glide.from) * turn::ease(t);
        let scene = self.layout.between(glide.base, progress, self.stage.len());
        self.stage.draw(&scene);
        true
    }

    fn page_width(&self) -> f64 {
        let width = f64::from(self.stage.book.offset_width());
        match self.layout {
            Layout::Single => width,
            Layout::Spread => width / 2.0,
        }
    }

    fn down(&mut self, event: &PointerEvent) {
        if !event.is_primary() || event.button() != 0 {
            return;
        }
        self.hurry();
        let x = f64::from(event.client_x());
        self.drag = Some(Drag {
            pointer: event.pointer_id(),
            x,
            y: f64::from(event.client_y()),
            last: (x, event.time_stamp()),
            speed: 0.0,
            going: None,
        });
    }

    fn moved(&mut self, event: &PointerEvent) {
        let x = f64::from(event.client_x());
        let Some(drag) = self
            .drag
            .as_mut()
            .filter(|d| d.pointer == event.pointer_id())
        else {
            return;
        };
        let dx = x - drag.x;
        let dy = f64::from(event.client_y()) - drag.y;
        let elapsed = event.time_stamp() - drag.last.1;
        if elapsed > 0.0 {
            drag.speed = (x - drag.last.0) / elapsed;
            drag.last = (x, event.time_stamp());
        }
        if drag.going.is_none() && dx.abs() > turn::TAP_SLOP && dx.abs() > dy.abs() {
            drag.going = Some(if dx < 0.0 {
                Direction::Forward
            } else {
                Direction::Back
            });
            let _ = self.stage.book.set_pointer_capture(event.pointer_id());
        }
        if let Some(direction) = drag.going.filter(|d| self.can(*d)) {
            let progress = turn::drag_progress(direction, dx, self.page_width());
            let (base, _) = self.start_of(direction);
            let scene = self.layout.between(base, progress, self.stage.len());
            self.stage.draw(&scene);
        }
    }

    fn up(&mut self, event: &PointerEvent) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        let dx = f64::from(event.client_x()) - drag.x;
        let dy = f64::from(event.client_y()) - drag.y;
        let Some(direction) = drag.going else {
            if dx.hypot(dy) <= turn::TAP_SLOP {
                self.tap(f64::from(event.client_x()));
            }
            return;
        };
        if self.can(direction) {
            let progress = turn::drag_progress(direction, dx, self.page_width());
            let finish = turn::finishes(direction, progress, drag.speed);
            if self.matches("(prefers-reduced-motion: reduce)") {
                let (base, start) = self.start_of(direction);
                let forward = (start < 0.5) == finish;
                self.rest(if forward { base + 1 } else { base });
            } else {
                self.glide(direction, progress, finish);
            }
        }
    }

    /// The browser took the gesture for a scroll: put the page back.
    fn cancel(&mut self) {
        if self.drag.take().is_some_and(|d| d.going.is_some()) {
            self.rest(self.view);
        }
    }

    /// A tap on the right of the book goes on, on the left goes back.
    fn tap(&mut self, x: f64) {
        let frame = self.stage.book.get_bounding_client_rect();
        let back_part = if self.layout == Layout::Spread {
            0.5
        } else {
            0.3
        };
        let direction = if self.view > 0 && x < frame.left() + frame.width() * back_part {
            Direction::Back
        } else {
            Direction::Forward
        };
        self.turn(direction);
    }

    fn key(&mut self, event: &KeyboardEvent) {
        let held = event.alt_key() || event.ctrl_key() || event.meta_key() || event.shift_key();
        let on_slider = event
            .target()
            .is_some_and(|t| t == *AsRef::<EventTarget>::as_ref(&self.stage.slider));
        if held || on_slider {
            return;
        }
        match event.key().as_str() {
            "ArrowRight" => self.turn(Direction::Forward),
            "ArrowLeft" => self.turn(Direction::Back),
            "Home" => self.rest(0),
            "End" => self.rest(self.last_view()),
            _ => return,
        }
        event.prevent_default();
    }

    /// Fill the screen, sideways on a phone that allows it, so both pages
    /// show; or go back.
    #[expect(
        clippy::disallowed_methods,
        reason = "asks the screen to turn sideways, which web-sys has no call for"
    )]
    fn full_screen(&self) {
        let Some(document) = self.window.document() else {
            return;
        };
        if document.fullscreen_element().is_some() {
            document.exit_fullscreen();
        } else if self.stage.root.request_fullscreen().is_ok() {
            let screen = Reflect::get(&self.window, &"screen".into());
            let turned = screen
                .and_then(|s| Reflect::get(&s, &"orientation".into()))
                .and_then(|o| {
                    let lock: Function = Reflect::get(&o, &"lock".into())?.dyn_into()?;
                    lock.call1(&o, &"landscape".into())
                });
            // Most computers and iPhones say no, which is fine.
            if let Some(promise) = turned.ok().and_then(|p| p.dyn_into::<Promise>().ok()) {
                let ignore = Closure::once_into_js(|_: JsValue| {});
                if let Some(ignore) = ignore.dyn_ref::<Function>() {
                    let _ = Reflect::get(&promise, &"catch".into())
                        .and_then(|c| c.dyn_into::<Function>())
                        .and_then(|c| c.call1(&promise, ignore));
                }
            }
        }
    }
}

/// The view a glide ends at.
fn landing(glide: &Glide) -> usize {
    if glide.to > 0.5 {
        glide.base + 1
    } else {
        glide.base
    }
}

/// Ask for the next frame while something is moving.
fn wake(shared: &Shared) {
    let mut reader = shared.borrow_mut();
    if reader.waiting || reader.glide.is_none() {
        return;
    }
    let Some(frame) = &reader.frame else { return };
    let asked = reader
        .window
        .request_animation_frame(frame.as_ref().unchecked_ref());
    reader.waiting = asked.is_ok();
}

/// Run `act` on each `name` event of `target`, then keep the book moving.
fn on<E: JsCast + 'static>(
    shared: &Shared,
    target: &EventTarget,
    name: &str,
    act: impl Fn(&mut Reader, &E) + 'static,
) -> Result<(), JsValue> {
    let shared = Rc::clone(shared);
    let listener = Closure::<dyn Fn(web_sys::Event)>::new(move |event: web_sys::Event| {
        // Changing the page can set off another event inside this one; the
        // first one finishes the job.
        if let (Some(event), Ok(mut reader)) = (event.dyn_ref::<E>(), shared.try_borrow_mut()) {
            act(&mut reader, event);
        }
        wake(&shared);
    });
    target.add_event_listener_with_callback(name, listener.as_ref().unchecked_ref())?;
    // The book lives as long as the page does.
    listener.forget();
    Ok(())
}

fn click(
    shared: &Shared,
    button: &HtmlElement,
    act: impl Fn(&mut Reader) + 'static,
) -> Result<(), JsValue> {
    on::<web_sys::Event>(shared, button, "click", move |r, _| act(r))
}

/// Open the book at the page the address names, and start listening.
///
/// # Errors
/// When the browser refuses a listener.
pub fn open(stage: Stage) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let hash = window.location().hash().unwrap_or_default();
    let page: usize = hash
        .strip_prefix("#page-")
        .or_else(|| hash.strip_prefix(FROM_PICKER))
        .and_then(|n| n.parse().ok())
        .unwrap_or(1);
    let (book, back) = (stage.book.clone(), stage.back.clone());
    let (next, full, slider) = (stage.next.clone(), stage.full.clone(), stage.slider.clone());
    let can_fill = window.document().is_some_and(|d| d.fullscreen_enabled());
    full.set_hidden(!can_fill);

    let mut reader = Reader {
        window: window.clone(),
        stage,
        layout: Layout::Single,
        view: 0,
        glide: None,
        drag: None,
        waiting: false,
        frame: None,
    };
    reader.layout = reader.layout_now();
    reader.stage.dress(reader.layout);
    let page = page.clamp(1, reader.stage.len()) - 1;
    reader.rest(reader.layout.view_of(page));
    let shared = Rc::new(RefCell::new(reader));

    let frames = Rc::clone(&shared);
    let frame = Closure::<dyn FnMut(f64)>::new(move |now: f64| {
        {
            let mut reader = frames.borrow_mut();
            reader.waiting = false;
            reader.step(now);
        }
        wake(&frames);
    });
    shared.borrow_mut().frame = Some(frame);

    click(&shared, &back, |r| r.turn(Direction::Back))?;
    click(&shared, &next, |r| r.turn(Direction::Forward))?;
    click(&shared, &full, |r| r.full_screen())?;
    on::<web_sys::Event>(&shared, &slider, "input", |r, _| {
        let view = r.stage.slider.value().parse().unwrap_or(r.view);
        r.rest(view);
    })?;
    on::<PointerEvent>(&shared, &book, "pointerdown", Reader::down)?;
    on::<PointerEvent>(&shared, &book, "pointermove", Reader::moved)?;
    on::<PointerEvent>(&shared, &book, "pointerup", Reader::up)?;
    on::<PointerEvent>(&shared, &book, "pointercancel", |r, _| r.cancel())?;
    on::<web_sys::Event>(&shared, &book, "dragstart", |_, e| e.prevent_default())?;
    on::<KeyboardEvent>(&shared, &window, "keydown", Reader::key)?;
    on::<web_sys::Event>(&shared, &window, "resize", |r, _| r.relayout())
}
