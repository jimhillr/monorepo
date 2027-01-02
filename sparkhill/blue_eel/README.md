# blue_eel

A Dioxus web app replicating the functionality of the [blue.eel.education](https://blue.eel.education) interactive letter and word tracing practice application.

Why it's named: it keeps the name of the live app it replicates, Blue Eel
at blue.eel.education, whose source is `jimhillr/BlueSteel` (outside this
repo).

## About

Blue Eel is a letter/word tracing practice tool designed to help learners develop handwriting skills, with particular support for those with dyslexia or other reading difficulties. This Dioxus/Rust implementation replicates the core application:

- **Home page**: "Blue Eel" title, "Writing made simple!" subtitle, and Try a letter, which plays the first letter at once (`StartsAtOnce` in `src/main.rs`)
- **Practice menu**: the Menu button (three lines) at the top left opens Letter Practice,
  Word Practice and Capital Practice, as the live app's left menu does
  (it has no capitals). Its foot shows the app's version (`Cargo.toml`'s)
  and the shared copyright line (`design_system_dioxus::Copyright`), which
  the home, Help and Privacy pages show at their foot where the left bar is
  closed
- **Settings panel**: the Settings button (three dots) at the top right opens Student (the
  learner's name), Sequence (the letters or words to practice) and
  Technique, as on the live app (`src/settings.rs`,
  `src/components/settings_panel.rs`). Save keeps them in `localStorage`
  and starts the open level again with them. The live app's Upload
  Practice switch, which sends tracings to S3, is left out (SPRK-006)
- **Letter practice**: Canvas-based letter tracing with animated demonstrations and writing guidelines
- **Word practice**: Word-level tracing practice
- **Progress tracking**: Letter sequences matching the original app, with retry and stabilize logic
- **Levels**: a level ends once every batch is open and every expression in it is stable (traced right first time `STABILIZE_COUNT` times). A level finished with Tracing starts again with Pattern, then with Freeform (`Technique::next`, as on the live app, whose step from Pattern to Freeform never runs because of a bug); only after Freeform does "Go" open the next level, back with Tracing: the word level after letters, the capital letter level after words, and the congratulations page after capitals
- **Congratulations page**: Shown when all expressions are mastered
- **Wrong page**: any other address, such as a mistyped or old link, shows
  the live app's "Sorry, you appear to have turned to the wrong page...
  (404)" with a sad face and Go back, which goes home
  (`src/pages/not_found.rs`), instead of a blank page. The deployed site
  answers such an address with a real 404 (`../blue_eel_cloudflare`'s
  release adds a `404.html`)
- **Each learner's progress**: the learner's name is typed as Student in the
  settings panel (kept under "Standard" when blank, as in the live app, and shown as "this device's practice"), and `src/progress.rs` saves
  each level's progress under it in the browser's `localStorage` after every
  tracing, so a reload carries on where they were and each learner on a
  device has their own. Nothing leaves the device. `?practice=` sessions are
  never saved
- **Practicing a few letters**: `?practice=` with letters or words, such as
  `/letter?practice=b,c`, `/word?practice=hi` or `/capital?practice=T`, practices only those, as one
  batch, instead of the whole level. Anything without a pattern is ignored, and a typed Sequence says so under its field (`src/left_out.rs`).
  The settings panel's Sequence, such as `d, f, fun`, does the same on
  every visit: single lowercase letters on the letter level, capitals on
  the capital level and longer entries on the word level. A level with
  nothing in the sequence has its own groups, and a sequence's progress is
  saved apart from the whole level's
- **Techniques**: as on the live app, the settings panel's Technique picker (or
  `?tech=Tracing`, `?tech=Pattern` or `?tech=Freeform`, which wins) sets how
  much the demonstration shows (`src/technique.rs`). Tracing, the default,
  animates every stroke; Pattern shows only each stroke's start and end
  dots, which stay on the canvas while the learner draws; Freeform shows
  nothing. After "I'm Ready to Try", Tracing leaves the dots on the canvas
  too, and a small "Hide dots" button lets the learner draw that letter
  freeform (Jim 2026-12-08, from the domain expert). The choice is kept in `localStorage`, and moving on to the next
  technique after a level (see Levels) keeps that one

## Technical Details

### Runway bar

**Off for everyone** (`RUNWAY_BAR` in `src/health.rs`; Jim, 2026-12-23): it
can't go on before sponsorship is live, and Blue Eel may never show it.
Its admin can turn the `runway_bar` flag on for chosen people on the Flags
page, so they preview it while signed in. For everyone else nothing asks for
`/v1/health`; `/money` stays public.

The strip across the top of the header is the shared `RunwayBar`
([design_system 0004](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md)),
set up in `src/health.rs`: it asks Blue Eel's own API once,
[`GET /v1/health`](../blue_eel_manage_worker/README.md#routes), stores
nothing (`e2e/runway.spec.ts`), and is left out while a learner is in a
session. The strip is gray when the API can't be reached, when it has no
[report](../../cost/docs/health.md#how-it-reaches-each-app) under 3 days
old, and for anyone signed out, whom the API doesn't answer. Its sheet,
`public/assets/runway.css`, is a copy of `design_system/css/health.css`; a
test fails when the two differ, so copy it again after changing the
original. `/money` (`src/pages/money.rs`) says
where the money goes. What each feature does when the free hosting runs
short is in [`../docs/degradation.toml`](../docs/degradation.toml).

### Counting use

[`src/usage.rs`](src/usage.rs) tells Blue Eel's own server that a page
opened and, on a signed-in adult's page, that it broke
([decision 0010](../docs/decisions/0010-count-use-without-tracking.md),
SPRK-039). It waits until the page is idle and has read whether a learner's
session is running, and sends nothing while one is. The native app has none
of it. The admin's **Usage** page (`/usage`,
[`src/experts/usage.rs`](src/experts/usage.rs)) shows the numbers.

### Seasonal touch

A few snowflakes, petals, suns or leaves in the header, from the shared
`SeasonalTouch`
([design_system 0006](../../design_system/docs/decisions/0006-seasonal-touches.md)),
set up in `src/seasonal.rs`. It is behind the `seasonal_touches` flag, off
unless the admin turns it on, and shows only to someone signed in. It stays off
the practice pages and out of a learner's session, so nothing moves while a
learner writes. `public/assets/seasonal.css` is a copy of
`design_system/css/seasons.css`; a test fails when the two differ.

### Canvas

The canvas component faithfully replicates blue.eel.education's `EelCanvas`:
- Writing guidelines at the correct ratios (cap, mean, base, beard lines)
- Color scheme: `#178CA4` user strokes, `#F9F7F0` background
- Letter and word demonstration animations drawn from the letter files bundled from `../tracing/letters/` (see "Letters as curves")

### Showing the first try

Before a level's first Done, the card says "Trace from the green dot, then
press Done." (`begin_message` in `src/components/practice.rs`), then only
"Begin!". For a learner who can't read, `src/canvas.js` sets `data-drawn`
on the practice page once they have drawn and lifted, and `app.css` puts a
ring around Done a second later and makes it swell three times (no swelling
when the device asks for less motion). The tracing check never reads the
mark. `e2e/first-try.spec.ts` tests it on a phone and a tablet, in both
looks.

The card's line is a `role="status"` region, on the page from the first
paint, so a screen reader says each answer. Its text is keyed by how many
times Done was pressed, so two misses in a row are two announcements.
Start, I'm Ready to Try, Done and Go are one button whose words change
(`on_main`), never one swapped for another, so the keyboard keeps its
place. `e2e/practice-says.spec.ts` tests both.

### Checking a tracing

When the learner presses Done (the check mark), the canvas hands its recording (the strokes in
canvas pixels and where its guide lines are) to `../tracing/src/tracing_check/`, which
checks it against the letter's pattern. Both are scaled so the cap line to
the base line is 100 units and moved to the left edge, so a letter can be
drawn anywhere across the canvas but must sit on the right guide lines. It
passes when its size and height on the lines, the start and end of every
stroke (no stroke missing, none extra) and the shape of its ink are close to
the pattern's. The tolerances allow for a wobbly finger, and a test checks
that no letter passes as another. A miss says "Try again!"; after
`RETRY_LIMIT` misses the next letter comes up and the missed one returns
later.

That is the `points` check, the default. The `curves` check
(`../tracing/src/tracing_check/curves.rs`) also judges stroke order and direction
against the letter files of the learner's letter set (`../tracing/letters/`
`../tracing/rigid-letters/` or `../tracing/ideal-letters/`, the `letters` mode); the
[tracing scorecard](../docs/tracing-scorecard.md) scores both. Which one
decides is the `tracing-check` mode (`src/modes.rs`): a domain expert
picks `points`, `curves` or `compare` under Check in Settings ("For domain
experts"), and the choice is kept on the device for that student. In
`compare`, today's check decides and a strip under the canvas shows both
verdicts with their reasons and measures, and lets the expert save the
tracing with a label as a file on the device (`../tracing/src/labelled.rs`).
The expert uploads the files on **Tracings**, which shows how often each
check agrees with every expert's labels (`src/experts/tracings/scorecard.rs`).

### Letter Sequences

Uses the same letter groupings as the original app:
1. b, c, d, f
2. g, h, l, r, s, t
3. a, e, i, o, u
4. v, m, n, p
5. j, k, w
6. q, w, x, y, z

Capital letters (`/capital`) come after the words. The live app has a
recorded pattern for every capital, but its order isn't known, so they are
grouped from straight strokes to curves:
1. L, T, I, H, E, F
2. A, V, W, M, N
3. K, X, Y, Z
4. C, O, Q, G, S
5. D, P, B, R, J, U

### Letter patterns

`../tracing/src/patterns.json`, bundled into the app, holds the patterns today's
`points` check reads, so the app fetches nothing at runtime and needs no
outside host. There is one pattern per letter, lowercase and capital, and
a word joins its letters' patterns. The letter files (in `../tracing`) were fitted
from them.

They are the live app's own hand-recorded letters (Jim confirmed they are his
to publish, 2026-11-27): each is a copy of
`patterns/<letter>/master.json` from Blue Eel's `eel3-data` S3 bucket, made
once, with the guide lines from its `dimensions` (in pixels on a 449 pixel
high canvas) written as the `boundary`, points rounded to 0.1 pixel, and the
doubled end point the recorder left on some strokes removed. `type` marks
each stroke's `start` and `end`, and `src/patterns.rs` tests that every
practice letter and word has a pattern. To change a letter, edit its `path`
in the JSON. (Before that they were Hershey font approximations, PR #709.)

### Letters as curves and the letters font

The letters fitted as curves, the checks and the scorecard are in their
own crate, [`../tracing`](../tracing/README.md), with no Dioxus in them;
the app uses it as a path dependency.

There are three sets of the same letters: `traced`, as fitted from the
recordings; `rigid`, with straight lines straight and round parts
perfect circles (`../tracing/rigid-letters/`, called `ideal` until
2026-12-08); and `ideal`, drawn on the guide lines like a computer
font's letters with the same strokes (`../tracing/ideal-letters/`). The `letters` mode
(`src/modes.rs`) picks the set a learner's demonstration, `curves` check
and letters font use. Each set is a numbered lettering version, `v0`
(traced, the default), `v1` (rigid) and `v2` (ideal), shown in the picker
as "v0 (traced)", "v1 (rigid)" and "v2 (latest)"; Settings, the compare
strip and every saved tracing show it, such as `v2 (ideal)`, so feedback
names the exact shapes. A version never changes once made; new shapes
are a new version ("Adding a lettering version" in
`../tracing/README.md`).

`public/assets/fonts/blue-eel-letters.ttf`, `blue-eel-letters-rigid.ttf` and
`blue-eel-letters-ideal.ttf` are
Blue Eel's own fonts, one per set, each with an `-aligned` twin built from
the set's letters aligned to the guide lines (the `aligned` mode), built from the letter files by
`src/font.rs` (a test, so it adds nothing to the app's download): each
stroke widened with round ends, `a` to `z`, `A` to `Z` and the space, about
10 KB each, with the set's lettering version in the font's version string.
The `font` mode switches all of the app's words to the learner's set's font,
the aligned one when the `aligned` mode is on too; the browser fetches it
only then. Rebuild them after a letter changes with
`UPDATE_LETTERS_FONT=1 cargo test letters_font`; a test fails while one is
out of date.

The `look` mode (`src/look.rs`) moves the pages onto the jimhillr design
system (`../../design_system`), off by default until the domain expert
approves it: `classic` keeps today's look, `design-system` puts
`data-theme="blueeel"` on `<html>` and adds the design system's tokens and
base CSS (compiled in, about 13 KB compressed), Blue Eel's theme
(`design/theme.toml`, teal on top of airy; regenerate `design/theme.css`
with `mise run render` in `design_system`) and `public/assets/look.css`, which
restyles the pages with `--ds-` tokens only. It follows the device's dark
mode: the tracing canvas reads its paper and ink from the same tokens.

### Learner sessions (off)

`src/learner_session.rs` and `src/components/learner_session.rs` are a
guardian's timed learner session (sparkhill decision 0006 item 4): Guardian
sign-in in the settings panel, Auth0 authorization code with PKCE in a few
lines of JavaScript (no OIDC library, so the download stays small; the
access token is the only thing used, and the API Worker checks it),
`prompt=login` and `max_age=0` on every sign-in, the learner picker, the
locked bar under the header, and sign-out at Auth0 when the time is up. The
lock is kept in `localStorage` (`blueeel.learner_session`) so a reload stays
locked; the token only in memory. It ships off (`ON` is `false` and
`CLIENT_ID` is empty until the `infra` auth0 stack makes the Blue Eel
application). Debug builds turn it on with
`localStorage.setItem("blueeel.dev.guardian", "on")`, which
`e2e/learner-session.spec.ts` does with Auth0 and the Worker mocked.

### Guardian mode

`src/guardian_mode.rs` and `src/components/my_learners.rs` are guardian
mode (sparkhill decision 0006 item 13, standards decision 0044): once a
guardian signs in, **My learners** in the learner picker opens the notice,
the adult question, adding learners and second-guardian invites, calling
the API Worker's `/api/guardian` with the in-memory token. It is
the old management app's My learners page moved into Blue Eel, with its own
copy of the JSON checked against
`../blue_eel_manage_worker/tests/guardians-wire.json`. It is reached only
through the guardian sign-in, so it is off while `ON` is.

### An educator's students

`src/components/students.rs` is **Your students** on My students (sparkhill
decision 0006 item 10): one card for each learner a guardian shared with
the educator, with the educator's own program for them, how they are doing,
and starting their timed practice on this tablet
(`src/components/students/practice.rs`), whose finished tracings go as
counts (`learner_session::tried_action`), never drawings. The educator
invites one family at a time. There are no classes.
Inviting opens with sharing (`LEARNER_SHARING`, or the `learner_sharing`
flag of the educator and of the guardian); until then the API Worker
answers 503 and the page says inviting families isn't open yet.
`e2e/journey-students.spec.ts` runs it against the real Worker.

### The experts' pages

`src/experts.rs` and `src/experts/` are the experts' and the admin's
pages (standards decision 0044, `auth_sdk` decision 0006, sparkhill
decision 0007 item 2), each a left-bar view at its own address
(`src/experts/routes.rs`): Start here (`/start-here`, `src/experts/start.rs`,
where an expert lands until they hide it: three steps, each with a count
from `GET /api/start`; hidden is one word on the device; `src/experts/whats_new.rs` counts
beside Questions and Feedback what came in since they last looked, from
`/api/whats-new`), Questions (`/questions`, `src/experts/questions.rs`,
what Blue Eel asks its experts, from `../docs/expert-questions.toml`),
Learners shared with me (`/shared-learners`),
Tracings, Feedback, Letters (`/lettering`), Contact sheets, Setup links,
the Practice lab (`/practice-lab`, `src/experts/lab.rs`, the experts'
modes that Practice settings used to show everyone) and, for the admin,
Experts (`/experts`, who may use them), Usage (`/usage`, how many people use Blue Eel), Flags (`/flags`) and Agent access
(`/agent-access#<code>`, `src/experts/agents.rs`: the shared
`feedback_manage` page where the admin lets an agent read the experts'
feedback for an hour; `e2e/agent-access.spec.ts` runs it against the real
Worker). They were the separate
management app. The practice pages also have a **Note on this practice**
button for an expert who opened them from the lab
(`src/experts/practice_note.rs`): it sends the lab's choices, the letter
on screen and the kind of device, never the tracing or a learner's name.
An expert signs in from `/experts` (**Expert sign-in**
on the Sign in view) with the same PKCE sign-in as a guardian, but asking for their
name and email too (`Purpose::Expert` in `src/learner_session.rs`); the
token stays in memory, and the API Worker checks it and Blue
Eel's access schema on every call. The pages are on the design system,
with `public/assets/experts.css` linked only there. They never open while
a learner session runs, and an expert's sign-in never unlocks one.

The release fetches them as their own wasm file, only when an adult opens
one of them (standards decision 0044 item 5, `src/experts/split.rs`), and
does the same with what only a grown-up opens: My learners, Data,
Sharing, My students, Your account, the session form, invitations, personas
and the help desk's forms (`src/grown_ups.rs`). A first visit, about
535 KB of JavaScript and wasm compressed, leaves both out (SPRK-013's limit is 600 KB); the grown-ups'
file is about 335 KB and the experts' about 345 KB. Before you add
something to the main file, ask whether a learner practicing with no
account needs it. `e2e/speed.spec.ts` weighs the live site after each
deploy.

`src/parts.rs` says how the split works and why `build.rs` passes `-O0` to
the linker: without it dioxus-cli 0.7.10's splitter blanks text the main
file still uses, which broke sign-in on 2026-12-22. `src/low_numbers.rs`
says how the same splitter can put a part back into a first visit, and what
prevents it. The release stops if either could happen
(`split_check` in `../blue_eel_cloudflare`), and
`e2e/release-build.spec.ts` checks sign-in on the live site after each
deploy. `dx serve`, the tests and the prerender don't split.

## Technology

Built with:
- [Dioxus](https://dioxuslabs.com/) - A React-like framework for Rust
- Dioxus Router for client-side navigation
- Blue Eel's own JavaScript (the drawing canvas, the device's storage,
  sign-in) in module files, `src/device.js`, `src/canvas.js` and
  `src/bevy.js`, called by name from `src/device.rs`: never `eval`, so the
  Content Security Policy has no `'unsafe-eval'` (SPK-T15)
- Rust Edition 2024

## Building

Install the tools this project's `mise.toml` names (Rust with the wasm
target, dioxus-cli 0.7.10, Node 24, wrangler and worker-build) with
`mise install`, then run the standard tasks (`../../standards/tasks/dioxus-web.toml`):

```bash
mise run dev      # dx serve on port 8080 with hot reload (the port Playwright expects)
mise run build    # cargo build
mise run release  # dx bundle --release into dist/, split into three wasm files
```

`mise run bevy` puts the Bevy practice screen's web build in
`public/bevy` for the practice-screen mode; the deployed site gets it
from `../blue_eel_cloudflare`'s release.

### The native app

`mise run dev:native` opens Blue Eel in a window of its own instead of a
browser tab ([decision 0009](../docs/decisions/0009-native-apps.md)). It is
the same crate and screens, built with the `native` feature in place of
`web`; a build with both is refused. So far it runs on Linux, as the test
bench for the tablet apps, and on [Android tablets](#the-android-app), and
nobody is offered it yet.

- **The window** (`src/native.rs`) is the system's own web view, through
  Dioxus desktop, which on Linux needs `libwebkit2gtk-4.1-dev`,
  `libgtk-3-dev` and `libxdo-dev` to build.
- **Its files** (the styles, the fonts, `device.js` and `canvas.js`) are
  compiled into the program (`src/native/files.rs`), so it loads nothing
  from the network. The design system look's shared sheets are the
  exception: `dx` puts those beside the program.
- **Device calls** go to those same two JavaScript files, except the few
  the app answers in Rust (`src/native/answers.rs`).
  `src/device/native.rs` hands the rest to `src/native/run.js`, and
  refuses anything that isn't a call, as on the web. `run.js` also keeps
  each answered call for ten seconds, because Dioxus 0.7 can otherwise
  lose an answer when the page's garbage collector runs first.
- **Progress and settings** are in a file, `blueeel/kept.json` in the
  system's place for apps' data (`~/.local/share` on Linux), where the
  website uses `localStorage`. Every rule about what is kept is one copy
  of Rust that both use, `src/kept.rs`, over a store that only gets, sets,
  removes and lists keys: `localStorage` through `device.js` on the
  website, the file (`src/native/kept_file.rs`) in the app. Each save
  writes a whole new file and swaps it in, so a crash or a flat battery
  never loses a learner's place, and only the person signed in to the
  computer can read it. `src/kept/cases.json` holds the rules' cases.
  `sessionStorage` stays with the window.
- **Its content security policy** (`src/native/page.rs`) is the web app's,
  tested against it, with what a Dioxus window can't do without: inline
  scripts and `eval`, which Dioxus uses itself. It names no website at all.
- **Its requests** (`src/native/servers.rs`) are sent from Rust, since the
  window has no web address and its policy names no website. They go to
  the addresses the website uses and nowhere else: Blue Eel's site and API
  Worker, from [`product.toml`](../docs/product.toml), and the sign-in.
  They carry no cookie, no origin and no referrer, follow no redirect, and
  use TLS 1.3 with post-quantum key exchange. `src/native/answers.rs`
  answers `device.js`'s `api.call` with them, and Send feedback, Ask for
  help and the experts' pages use them too.
- **Links** (`src/native/links.rs`): one of Blue Eel's pages opens in the
  window, and anything else, or a page the website opens in a new tab, in
  the system's browser. A link to send someone names the website.
- **It is the website's app** ([SPRK-035](../docs/requirements.md)): the
  same pages and components, with no page of its own. Only what the
  decision's [table](../docs/decisions/0009-native-apps.md#what-differs-and-why)
  lists may differ, and the code for it stays in `src/native/` and
  `src/device/native.rs`.

- **Sign-in** (`src/native/sign_in.rs`) opens the system's browser and
  waits on a port of this device ([`auth_sdk`](../../auth_sdk/README.md)'s
  `native::loopback`). It answers `device.js`'s `session.signIn`,
  `session.boot` and `session.signOut`, so all that follows is the
  website's code. Where the website is loaded again, the app starts its
  pages again in the same window. The token stays in memory, and the
  browser is signed out of Auth0 at once.

- **The grown-up check** (`src/native/grown_up_check.rs`): "What is 7
  times 8?" in one dialog the shell draws, before a sign-in, a grown-ups'
  page, a page whose form sends something, or a link out. It lists
  the pages that open without it, so a new page asks until it is listed.
  Answered for a page, it asks again only once Home or a practice page has
  opened; answered for a sign-in or a link elsewhere, it counts for that
  press. It is in memory only, and the website has none. It is Apple's
  "parental gate", not consent.

It signs in with the website's Auth0 application, whose addresses on the
device are in the `infra` auth0 stack. Nobody has signed in on the real
tenant yet ([native-1-first-real-sign-in](../issues/native-1-first-real-sign-in.md)).
The Bevy practice screen is left out while it is on trial.

`cargo test` opens the app's window on a hidden screen and signs in to a
pretend tenant, with Blue Eel's real API Worker and account service
running on the same device (`src/native/window_test/`). It needs
`xvfb-run`, `curl`, `openssl`, `wrangler` and `worker-build`.

### The Android app

The same native app, in Android's web view, for tablets with Android 9 or
newer. Everything only Android needs is in `android/` and named in
`Dioxus.toml`:

- **`MainActivity.kt`** is the app's one screen. It is Kotlin because
  Android starts an app only through its own languages. It gives the app its
  folder, keeps the page clear of the clock and the keyboard, opens links
  out, and hands the Back button to the page (`src/native/back.rs`): Back
  closes a grown-up check, else opens the page before, else shows the home
  screen with Blue Eel still open. It also opens the browser to sign in and
  asks where to save a file.
- **`AndroidManifest.xml`** asks for the internet and nothing else, and names the
  one address of its own that a browser can open the app by. Turning
  the tablet, split screen, dark mode and larger text change the page's size
  without starting it again, so a letter half traced stays.
- **Nothing is backed up** (SPRK-006): the file is in the folder Android
  never backs up, and `allowBackup` and `res/xml/keep_on_this_device.xml`
  leave out everything else, for Google's cloud and for a new device.
- **Requests** trust the website certificates in Android's own folder of
  them (`src/native/servers.rs`).
- **Sign-in** opens the tablet's browser over the app, which comes back by
  opening `com.jimhillr.ajm4nd0cm://callback` (`src/native/app_link.rs`).
  Any app or page can open that, so an answer counts only when it carries
  the secret of the sign-in that waits. It works on the real site once the
  Infra Apply run that adds the address to Blue Eel's Auth0 application has
  passed (`installed_too` in `infra/src/constructs.rs`). A browser that
  stays on the page that signs it out is left after 10 seconds.
- **Files**: Android's own screens ask where to save one and which to
  choose, so the app needs no permission. A chosen file, such as a signed
  consent form, is kept for a minute for the page to read
  (`src/native/chosen_files.rs`).

```bash
mise run android         # build it for an emulator
mise run android:tablet  # use it on a tablet emulator, with touches
mise run release:android # the unsigned .aab for tablets, in dist/android
```

They need Google's SDK and NDK (`ANDROID_HOME`, `ANDROID_NDK_HOME`), Java 17
and, for the emulator, KVM. `mise run ci` leaves them out;
`.github/workflows/pull-request-android-tablet.yml` runs them when a pull
request changes the native app, and by hand. `tests/android_tablet/` is the
test: with no connection it traces a letter by touch, turns the tablet,
halves the screen, goes back and out, and finds the progress again after
Android stops the app. With one, it answers the grown-up check, asks the real
API about an invitation code nobody has, and opens the browser. Then a
grown-up signs in with the browser to a stand-in for Auth0, with Blue Eel's
real API Worker on the same computer, sends in a signed form and saves a copy
of their data. It needs `curl`, `openssl`, `wrangler` and `worker-build` for
that. It reads the permissions, the addresses that open the app, the backup rules and the Android version out of the built app,
and fails on a crash.

### The iPad app

The same native app, in the iPad's web view, for iPads with iPadOS 17 or
newer. Everything only an iPad needs is in `ios/`, named in `Dioxus.toml`
and `mise.toml`, and in `src/native/ipad.rs`:

- **`Info.plist`** makes it an iPad app that turns every way up, can share
  the screen, and asks for no permission.
- **`PrivacyInfo.xcprivacy`** is the privacy manifest Apple requires: what
  accounts keep, that nobody is tracked, and why the app reads its own
  file's details.
- **`Assets.xcassets`** is the icon, made by `mise run favicons` in
  [`design_system`](../../design_system/docs/favicons.md).
- **Nothing is backed up** (SPRK-006): before each save the app marks its
  folder as one iCloud leaves out. If it can't, it keeps nothing.
- **`src/native/ipad.rs`** and `src/native/ipad/` have the crate's only
  `unsafe` code, the calls to Apple for that mark, for opening links and for
  the two below
  ([exception](../../standards/docs/rust.md#approved-unsafe-exceptions)).
- **Sign-in** opens Apple's own sheet over the app
  (`ASWebAuthenticationSession`, `src/native/ipad/sheet.rs`), on the same
  address as Android's. Only Blue Eel hears the answer, so the app registers
  no address anyone could open it by. The sheet has cookies of its own and
  forgets them as it closes, so no browser has to be signed out. Closing it
  leaves the person where they were.
- **Files**: iPadOS's own screens ask where to save one and which to choose
  (`src/native/ipad_files.rs`), so the app needs no permission. The web
  view's own menu isn't used: for a photo it offers the camera, which would
  close an app that has no permission for it. Someone with a signed form on
  paper scans it in the Files app first. What passes through is deleted after
  a minute.

```bash
mise run ipad           # build it for a simulator
mise run ipad:simulator # use it in an iPad simulator, with touches
mise run release:ipad   # the unsigned app for iPads
```

They need a Mac with Xcode 26 or newer. `mise run ci` leaves them out;
`.github/workflows/pull-request-ipad.yml` runs them on a GitHub macOS runner
when a pull request changes the iPad's own files, and by hand.
`tests/ipad/` is the test: with no connection it traces a letter by touch,
turns the iPad, closes and opens the app and finds the progress again, in a
folder with the mark. With one, it answers the grown-up check, asks the real
API about an invitation code nobody has, and opens Safari. Then a grown-up
closes the sign-in sheet, signs in to a stand-in for Auth0 with Blue Eel's
real API Worker on the same Mac, saves a copy of their data and sends in a
signed form. It needs `curl`, `openssl`, `wrangler` and `worker-build` for
that. It checks the settings, the privacy manifest and the icon in the built app, and fails on a
crash. It can't share the screen with a second app, which takes a person's
drag, or rest a palm.

Its touches are the Mac's mouse in the simulator's window, and it finds
iPadOS's own buttons by the names the Simulator tells macOS. It reads the page
through `src/native/driven.rs`, which is only in a build with the `driven`
feature; the test fails if the release has it. `tests/tablet/page.rs` is what
the Android and iPad tests share.

## Testing

```bash
mise run native # the native app: clippy, build, tests
mise run test   # cargo test, then the Playwright tests (mise run e2e)
mise run e2e    # only the Playwright tests
```

The Playwright tests in `e2e/` drive the app in a browser: Begin, tracing a
letter right and a scribble ("Try again!"), the Pattern and Freeform
techniques (`e2e/technique.spec.ts`, which reads the canvas's pixels, and
"Go" from Tracing to Pattern to Freeform), and "Go" from the letter level to
the word level and on to the congratulations page. They keep each level short
with `?practice=`, and trace a letter by following the demonstration's own
path, which the canvas hands out as `window.eelCanvas.demonstrationPath()`.
`e2e/touch.spec.ts` traces with a finger instead of the mouse (SPRK-007,
E2E-004): in the phone-size project, `e2e/touch.ts` sends real touches
through Chromium DevTools, one finger or several, so the tests trace a
letter, rest a palm on the canvas before or while tracing (a broad touch,
or one that lands first and stays still while a later one moves or taps,
never draws), run a stroke off the canvas, and check the page neither scrolls nor zooms.
`e2e/zoom.spec.ts` pinches with two of the same fingers: the pages zoom in and
out, the writing area doesn't, and on a page zoomed in until the writing area
fills the screen, one finger draws and two zoom back out.
`e2e/pen.spec.ts` draws with a tablet's pen beside a resting hand: the pen
takes the stroke, and no finger draws until it has been away ten seconds
(`PEN_AWAY_MS` in `src/canvas.js`). `e2e/pen.ts` makes up the pen's events
the way an iPad and an Android tablet mark them, so a real one of each is
tried by hand
([runbook](../../standards/docs/runbooks/try-blue-eel-with-a-pen.md)). Nothing free drives
Safari on a real iPhone or iPad, so when a touch feature ships, someone
checks it by hand on one before calling it done (human task HUM-8HB7,
[runbook](../../standards/docs/runbooks/check-blue-eel-touch-on-iphone.md)).
`mise run e2e` runs `npm ci`, installs Playwright's Chromium (the
`PLAYWRIGHT_BROWSERS` in `mise.toml`), builds the app with `dx build`, and
runs `npm test`, which starts `mise run dev` (dx serve on port 8080) itself
or reuses one already running. It saves a JSON report in
`target/evals-reports/` for the evals. Outside CI, a tool it can't install
skips the tests with a note, and without Playwright's own browser it uses
the machine's Chromium and leaves `@network` tests to PR CI.

`mise run native` runs the Rust tests again in the native app's build, and
`src/native/window_test.rs` opens the real window on a virtual display
(`xvfb-run`), practices a letter, a word and a capital with a mouse
(`xdotool`), and opens Practice settings, Help and Privacy. It runs the
store's cases of `src/kept/cases.json` on `device.js` there too, then opens
a second window, which has to carry on where the first stopped. It fails if the
page's policy refused anything, or if `strace` sees the app or its web view
reach for any address but this device, a name lookup included: a learner
without an account needs no connection. `src/native/window_test/servers.rs`
does the rest: with no connection, an invitation, Send feedback and Ask for
help each say so while practice carries on; then, against the real API
Worker under `wrangler dev`, each works, and a pressed link opens in the
window or the system's browser. On the way it meets the grown-up check:
answered, missed and closed with Escape. A test never reaches the live servers.
Without WebKit or a tool it needs, each skips itself outside CI and says so.

`e2e/guardian-worker.spec.ts` runs a guardian end to end (sparkhill
decision 0006) against the real API Worker: it builds
`../blue_eel_manage_worker` and runs it under `wrangler dev` with a local
D1 holding one appointed expert (`e2e/manage-worker.ts`), and sends Blue
Eel's calls to the live API origin there instead. It needs `wrangler` and
`worker-build`, which this project's `mise.toml` installs; without them it
fails in CI and is skipped anywhere else. The Worker runs with
`GUARDIAN_SIGN_UP` on and checks real
RS256 tokens from auth_sdk's stand-in tenant (`e2e/test-tenant.ts`), so a
new adult signs in, adds a learner and starts their session, and someone
who answers as a child is kept out, with the Worker's D1 checked each time.
Its last test signs in as the guardian persona and checks the banner,
**Stop**, and that the tester's own learner never shows while it is on.

Every test runs under the Content Security Policy the live site sends
(`../blue_eel_cloudflare/_headers`): `e2e/csp.ts` adds it to each page
`dx serve` answers and fails the test on any violation report, so specs
import `test` and `expect` from `./csp`, not `@playwright/test`.

The tests tagged `@smoke` (Begin, tracing, every level, the techniques,
the menu, settings and sequence, saved progress, privacy, install,
accessibility, page titles, the wrong page, first paint, speed, word fit
and turning the phone) also run against the live site after every deploy, and
their report feeds the `cd` evals in `../evals.toml`. With `BASE_URL` set,
the tests start no dev server and keep a video, screenshot and trace of
each failing test. To run them against production by hand:

```bash
BASE_URL=https://blue-eel.jimhillr.com npx playwright test --grep @smoke --project chromium
```

To run all CI checks (formatting, linting, build, the Rust tests with
their evals report, `mise run native` and `mise run e2e`):

```bash
mise run ci
```

## Deploying

`mise run release` bundles the app into `dist/public`, and
`../blue_eel_cloudflare`'s release finishes it with its headers and route
pages. `../blue_eel_manage_worker` deploys that with its Worker, at
<https://blue-eel.jimhillr.com>, on every push to `main` that
changes the app. `Dioxus.toml` and `index.html` give the page the live app's
title, description, theme color and a viewport that lets people zoom, and link the web app
manifest and icons in `public/assets/` (dx 0.7 copies `public/` to the
bundle's root as it is, so they keep their `/assets/` addresses), so the
app installs to a phone's home screen and opens full screen like the live
one. The icons come from the jimhillr favicon system: `[[extra]]` `blue_eel` in
[`../docs/favicon.toml`](../docs/favicon.toml) (run `mise run favicons` in
`design_system` after changing it).

A new page is a route in `src/main.rs` and one entry in
`src/site_pages.rs`: its address, title, description, whether search may
list it and words to check. The release's files and headers, the prerender,
the usage count's page names and the tests all read that list. A link to it
in the left bar is one entry in `views!` in `src/actor.rs`.

Release prerenders every page (WEB-101, WEB-201, WEB-306,
SPRK-018): `cargo run -- prerender dist/public` (`src/prerender.rs`)
renders the header and each route's page from the app's own components
with `dioxus-ssr`, the renderer Dioxus 0.7's static generation uses, into
`index.html`'s empty `#first-paint`, and sets the route's own title,
description and Open Graph title and description. Search engines and
agents read each page's words with no script, and a learner sees the page
before the wasm has downloaded and run (on a throttled phone the
largest paint of `/` and `/letter` fell from about 5.9 s to 0.26 s with
the hand copy this replaced). Its buttons are disabled and it has no
element ids; it shows only while `#main` is empty and
`public/assets/first-paint.js` removes it once the app draws. The script
also keeps a practice page's path in the tab, so Practice settings opened
from the prerendered page goes back there (`src/way_back.rs`). Prerendering
runs only on the build machine, so `dioxus-ssr` is not in the wasm. `dx serve`
leaves it empty, so `e2e/first-paint.spec.ts` runs against a built site
(`BASE_URL`), and `src/prerender.rs`'s tests check the markup in CI. To
try it, run `mise run release` in `../blue_eel_cloudflare` and serve
`dist/public`.

Why not Dioxus's own static generation (`dx bundle --ssg`): it needs the
fullstack server build and hydration, which would change how the app
starts and add a server feature to a client-only app; rendering the same
components with `dioxus-ssr` at release gives the same HTML with none of
that.

Who signed in is on the page before the app is (PERF-304). On the load
that comes back from Auth0, `public/assets/first-answer.js`, first in the
`<head>`, swaps the code for a token and asks `/api/me`, both without a
CORS preflight, and names them in the prerendered header. The app takes
both answers over from `window.blueEelFirst` (`src/device.js`), so nothing
is asked twice. On a throttled phone the name shows after 2.0 s; it took
6.1 s when it waited for the app (2026-12-30, simulated link). The script
does nothing on any other visit, asks nothing about a learner, and names
nobody on a device with a learner's session. Anything optional, such as a
visit count or a crash report, waits until `blueEelFirst.me`'s `answer`
has come. `e2e/first-answer.spec.ts` holds this.

SPRK-013 holds Blue Eel's speed: `e2e/speed.spec.ts` times the first
paint on a throttled phone, the first visit's download, and a tracing's
answer, from the app's own `performance.mark`s (`eel-check-tapped` when
Done is tapped, `eel-check-answered` once the answer is painted, measured as
`eel-check`, in `src/components/practice.rs`).

## License

See LICENSE.md in the repository root.
