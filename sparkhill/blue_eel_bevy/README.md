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

## Measures

Step 4 of the experiment, measured 2026-12-21 on the live site
(`blue-eel.jimhillr.com`) by
[`e2e/bevy-speed.spec.ts`](../blue_eel/e2e/bevy-speed.spec.ts), with the
canvas measured the same way beside it. The browser was headless Chromium
in a cloud container, which has no GPU: WebGL2 came from SwiftShader,
which draws on the CPU in the browser's GPU process. CPU slowdown (4x is
Lighthouse's mid-range phone, SPRK-013) reaches the page, not that
process, so the Bevy numbers mix a slowed page with an unslowed software
GPU. They are a fair comparison with the canvas here, not a phone's
numbers.

| What | Canvas | Bevy |
| --- | --- | --- |
| Download, over the wire (Brotli) | nothing more | 2,549 KB: `game_bg.wasm` 2,534 KB, `game.js` 15 KB |
| Download, raw | nothing more | 9,892 KB (`game_bg.wasm` 9,794 KB) |
| Against the 600 KB first-visit budget (WEB-304, SPRK-013) | within | 4.2 times the budget, on top of the app's own |
| Start to the screen ready, slow phone (1.6 Mbps, 150 ms, 4x CPU, cold cache) | at once | 16.1 s |
| Pen move to its ink on screen, 1x CPU (median, worst) | 6 ms, 17 ms | 10 ms, 18 ms |
| Pen move to its ink on screen, 4x CPU (median, worst) | 10 ms, 18 ms | 22 ms, 27 ms |
| Page frames a second while drawing, 1x CPU | 60 | 49 (longest frame 60 ms) |
| Page frames a second while drawing, 4x CPU | 60 | 41 (longest frame 89 ms) |
| Screen redraws a second while drawing, 1x / 4x CPU | every move | 14 / 9 |
| Time to take in the letter's 124 pen moves, 1x / 4x CPU | 4.2 s / 6.1 s | 9.3 s / 14.2 s |
| Memory after a tracing: JavaScript heap | 3.2 MB | 4.9 MB |
| Memory after a tracing: wasm | 5.9 MB (the app) | 5.9 MB (the app) + 9.9 MB (Bevy) |

What the numbers say:

- **Size.** The Bevy build alone is over four times the whole first-visit
  budget, so it can only ever be fetched behind its mode, as it is now.
  `wasm-opt -Oz` on the live wasm takes it from 10.0 MB to 8.6 MB raw but
  saves under 1% compressed (2.81 MB to 2.80 MB with `gzip -9`), so it would not
  come near the budget. The files' names carry no hash, so they are
  served `max-age=0, must-revalidate`: a second practice revalidates them
  (a 304) instead of downloading them again.
- **Tap to ink.** Each pen move that Bevy draws is on screen within about
  two frames, a little slower than the canvas, which paints in the pointer
  event itself.
- **Frame rate.** Bevy redraws far fewer times than the pen moves: about
  70 ms a frame unslowed here and 110 ms at 4x. Pen moves wait for the
  page, so a letter took twice as long to take in, and the rest of the
  page dropped frames (longest 89 ms at 4x, against 27 ms with the
  canvas). Much of a Bevy frame here is SwiftShader's; a phone's GPU
  would draw faster, which only a real device can show.
- **Memory.** Bevy adds about 10 MB of wasm memory and 1.7 MB of
  JavaScript heap; its GPU memory (meshes, textures) is not counted.

Which devices can run it: Chromium with WebGL2 runs it (here through
SwiftShader); without WebGL2 the page falls back to the canvas
(`e2e/bevy.spec.ts`). Safari, Firefox and real phones and tablets were not
reachable from the container; the repository keeps no list of test
devices, so the experts' own devices are the next measure, with the
decision record (step 5).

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
