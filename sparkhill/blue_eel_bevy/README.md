# blue_eel_bevy

Blue Eel's practice screen in Bevy (an experiment).

Blue Eel's practice screen built a second time with the
[Bevy](https://bevyengine.org) game engine, so Blue Eel's domain experts
can say whether it feels better than the web app's canvas (Jim,
2026-12-05: "We should also roadmap and experiment where we build blue
eel in bevy and load it behind a feature flag to gather feedback for our
domain expert"). The plan is design section 6 of
[the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md);
the steps are in
[bevy-practice-screen-experiment](../issues/bevy-practice-screen-experiment.md).
This crate is step 2; step 3 puts it in the web app behind the
`practice-screen` mode. It ends with a decision record, and is deleted if
the answer is to keep the canvas.

Why it's named: it is Blue Eel (`blue_eel`) built with Bevy (`_bevy`).

## What it does

One letter or word, from `?practice=` in the page's address (or the first
argument on the desktop), else **b**:

1. **Watch.** The demonstration draws itself stroke by stroke at an even
   speed, from the same letter files and layout as the web app
   ([`sparkhill_tracing`](../tracing/README.md)). The button under the
   lines (a chevron) skips it.
2. **Trace.** A green dot marks where each stroke starts and an orange dot
   where it ends. The learner's ink is a smooth line that tapers at both
   ends like a pen stroke. The corridor around the letter lights up as
   the pen covers it, and the ink turns orange while it is off the letter.
3. **Done.** The check mark (or Enter) asks the `curves` check, the same
   one the web app's `curves` mode uses. A pass turns the corridor green,
   with a burst of sparks, and the arrow plays the demonstration again. A
   miss turns the ink orange and the back arrow clears it for another try.
   The miss's words (such as "Start at the other end!") come with step 3,
   when the web page around the screen shows them; this crate draws no
   text, so it needs no font.

It draws nothing while the screen is still: frames run only while the
demonstration or the reward moves, and otherwise only on input.

## Inside the web app

A learner whose `practice-screen` mode is `bevy` gets this screen in
Blue Eel's practice page in place of the canvas
([`bevy_js.rs`](../blue_eel/src/bevy_js.rs)). The page drives it with the
same calls it makes of the canvas, `window.eelCanvas`'s `drawLetter`,
`clear`, `showMarks`, `startRecording`, `setLive` and `stopRecording`:
the web build exports them (`src/web.rs`), they wait in `src/embed.rs`
until the next frame, and the page judges the recording itself, as
before. There the screen draws no button and takes no Enter key, since
the page has its own buttons and words, and it plays no reward. The
build finds the page's canvas by its `data-eel-bevy` attribute; with
none it is the standalone screen above. The web app's Cloudflare release
serves the build from `/bevy/` on its own site.

## Measures so far

| What | Now |
| --- | --- |
| Web build, wasm (`release:web`, before wasm-opt) | 10.0 MB raw, 2.8 MB gzip |
| JavaScript glue | 98 KB |
| Requests | its own four files only |

The web app's budget is 600 KB of JavaScript and wasm on a first visit
(SPRK-013), so the Bevy screen would be fetched only when its mode asks
for it (step 3). Step 4 measures it properly on a throttled phone.

## Layout

| File | What |
| --- | --- |
| `src/lesson.rs` | The demonstration as strokes, the pen that draws it, the recording the checks read |
| `src/practice.rs` | The screen's state: watch, trace, done, again |
| `src/corridor.rs` | Which stretch of the letter the pen has covered |
| `src/stage.rs` | Line units to the window and back, and the button |
| `src/ink.rs` | Tapered ribbons, dots and bars as triangles |
| `src/shapes.rs` | What each layer shows |
| `src/screen.rs` | The Bevy plugin: one mesh per layer, rebuilt on change |
| `src/embed.rs` | The web page's calls, waiting for the next frame, and what it reads back |
| `src/web.rs` | The web build's exports for those calls, and its events to the page |
| `web/_headers` | The web build's headers: connections to its own origin only |

How to build, test and run it is in [CONTRIBUTING.md](CONTRIBUTING.md).
