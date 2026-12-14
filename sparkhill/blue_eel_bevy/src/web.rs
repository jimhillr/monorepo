//! The web build's side of `embed.rs`: the functions Blue Eel's page calls
//! from its `window.eelCanvas` (`blue_eel/src/bevy_js.rs`), and the events
//! the screen sends back to it on `window`. Each call wakes the screen,
//! which otherwise draws nothing while it is still.

use crate::embed::{self, Call};
use crate::practice::Technique;
use bevy::prelude::*;
use bevy::winit::{EventLoopProxy, WakeUp};
use std::cell::RefCell;
use wasm_bindgen::prelude::wasm_bindgen;

thread_local! {
    static WAKE: RefCell<Option<EventLoopProxy<WakeUp>>> = const { RefCell::new(None) };
}

fn send(call: Call) {
    embed::send(call);
    WAKE.with(|w| {
        if let Some(proxy) = w.borrow().as_ref() {
            // Fails only once the event loop has gone, when nothing is
            // left to wake.
            let _ = proxy.send_event(WakeUp);
        }
    });
}

/// `drawLetter(demonstrationJson, technique)`.
#[wasm_bindgen]
pub fn eel_draw_letter(demonstration: &str, technique: &str) {
    if let Some(strokes) = crate::lesson::strokes_from_json(demonstration) {
        send(Call::DrawLetter(strokes, Technique::parse(technique)));
    }
}

/// `clear()`.
#[wasm_bindgen]
pub fn eel_clear() {
    send(Call::Clear);
}

/// `showMarks()`.
#[wasm_bindgen]
pub fn eel_show_marks() {
    send(Call::ShowMarks);
}

/// `startRecording()`.
#[wasm_bindgen]
pub fn eel_start_recording() {
    send(Call::StartRecording);
}

/// `setLive(on, units)`; the corridor's own reach stands in for `units`.
#[wasm_bindgen]
pub fn eel_set_live(on: bool) {
    send(Call::SetLive(on));
}

/// Asks for the recording; the page reads it with [`eel_recording`] once
/// `eel-bevy-recorded` arrives.
#[wasm_bindgen]
pub fn eel_flush() {
    send(Call::Flush);
}

/// The recording, as `stopRecording()` returns it.
#[wasm_bindgen]
#[must_use]
pub fn eel_recording() -> String {
    embed::recording()
}

/// `demonstrationPath()`, as JSON.
#[wasm_bindgen]
#[must_use]
pub fn eel_demonstration_path() -> String {
    embed::path()
}

/// Keeps the event loop's proxy, so the page's calls can wake the screen,
/// and passes the screen's events on to the page.
pub struct WebPlugin;

impl Plugin for WebPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, keep_proxy)
            .add_systems(Last, tell_the_page);
    }
}

fn keep_proxy(proxy: Option<NonSend<EventLoopProxy<WakeUp>>>) {
    if let Some(proxy) = proxy {
        let proxy = proxy.clone();
        WAKE.with(|w| *w.borrow_mut() = Some(proxy));
    }
}

fn tell_the_page() {
    let Some(window) = web_sys::window() else {
        return;
    };
    for name in embed::events() {
        if let Ok(event) = web_sys::Event::new(name) {
            let _ = window.dispatch_event(&event);
        }
    }
}
