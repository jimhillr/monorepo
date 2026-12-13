# Contributing to sparkhill/blue_eel_bevy

## Getting started

Install the toolchain with mise (see the root AGENTS.md "Dev commands"):

```bash
cd sparkhill/blue_eel_bevy
mise install
mise run ci           # fmt, clippy, build, cargo test
cargo run -- fun      # the desktop window, practising "fun"
mise run release:web  # the web build, in dist/web
```

Serve `dist/web` with any static file server and open
`/?practice=b`. In a headless browser, launch Chromium with
`--use-angle=swiftshader` and take screenshots at device scale factor 1:
at 2, winit sizes the canvas in physical pixels and the screen looks
zoomed in.

## Rules for this crate

- Letters, their layout and the checks come only from
  `sparkhill_tracing`, never from copied paths, so this screen and the
  web app's canvas always judge the same way.
- Keep logic out of the Bevy systems: `practice.rs`, `lesson.rs`,
  `corridor.rs`, `stage.rs`, `ink.rs` and `shapes.rs` are plain Rust and
  `cargo test` covers them; `screen.rs` only wires them to Bevy.
- Draw on change only: a still screen asks for no frames (`pace` in
  `screen.rs`).
- Inside the web app, answer every call the page makes of its canvas
  (`window.eelCanvas`, `../blue_eel/src/canvas_js.rs`), so the page
  needs no change of its own; `../blue_eel/src/bevy_js.rs` checks the
  list. Run the page with the build with `mise run bevy` then
  `mise run dev` in `../blue_eel`.
- Nothing leaves the device (SPRK-006): no requests, no analytics, no
  telemetry. `web/_headers` allows connections to the page's own origin
  only.
- Bevy is pinned to the version `controlled_chaos` uses, so the repo
  builds and audits one Bevy. Bump both together.
