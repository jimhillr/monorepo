# End-to-end UI testing: Playwright, rustwright and what to change

Jim asked on 2026-12-21: "Can we have fable do an analysis of our usage of
playwright? It is one of the few non rust tools we use. Would rustwright be
an improvement? What gaps does it have? Do we have mobile app testing gaps?
Do a deep dive into e2e UI testing standards and propose changes if they
could improve things. Consider the cost of ci runners and time to test.
Consider advantages of using rust native solutions and code rather than
typescript. Try not to introduce new things like python."

This page is the research. The choices it leads to are
[decision 0053](../decisions/0053-e2e-ui-testing.md) (Proposed), and each
change is an issue file listed under [What to change](#what-to-change).
It follows [decision 0005](../decisions/0005-browser-testing.md)
(2026-11-26), which kept Playwright and named when to look again.

Everything here was read from `main` at `7799d5c` on 2026-12-21, or run
that day in a cloud sandbox (4 cores, 15 GB). What could not be checked is
said where it matters: this session cannot read GitHub Actions, so CI job
times come from the [CI minutes research](../../../forge/docs/research/2026-12-ci-minutes.md)
of 2026-12-06, not from this week.

## The short answers

1. **Playwright is doing its job, and it is not what makes CI slow.** Bear
   Down's 226 browser test runs took 95 seconds here. The cold debug build
   before them took 79 seconds, and in CI the tool installs and three
   compiles around them take most of a 10 to 13 minute job.
2. **Rustwright would not be an improvement today.** Its Rust crate is two
   weeks old, drives Chromium only, has no role locators, no network
   stubs, no fake clock, no recording and no test runner, and it reports
   to PostHog on every launch unless told not to. Our tests use all of
   those. A second, unrelated project with the same name is closer in
   shape but is one person's v0.1.0.
3. **The Rust-native win is one layer down.** About half of our 433
   browser tests check what a page renders or what a click changes. Blue
   Eel already tests that in Rust with no browser: 257 tests in half a
   second. Moving those checks is where Rust replaces TypeScript, cuts
   time and starts counting toward coverage.
4. **Yes, there are mobile gaps.** Four of six apps never run in WebKit,
   the engine behind every iPhone and iPad browser. Blue Eel's tracing,
   made for a finger on a tablet, is tested only with a mouse in Chromium.
   No native app (cahokia mobile, the games' Android builds) is ever
   launched by a test.
5. **The standards have drifted.** [testing.md](../testing.md) describes
   tests we don't have and a way of running them we no longer use, the six
   `playwright.config.ts` files are near copies that disagree on which
   browsers run, and decision 0005's own to-dos were never done as
   written.

## What we run today

Six projects have Playwright tests, written in TypeScript on Playwright
1.66 with Node 24. A seventh use is the demo recorder for review decks
(`docs/reviews/demo-recorder`), which is not a test.

| Project | Spec files | Tests | Lines | Browsers in CI | Test runs per CI run |
| --- | ---: | ---: | ---: | --- | ---: |
| [sparkhill/blue_eel](../../../sparkhill/blue_eel/playwright.config.ts) | 33 | 120 | 4,090 | Chromium desktop, Chromium as a Pixel 5 | 240 |
| [bear_down/web](../../../bear_down/web/playwright.config.ts) | 29 | 111 | 2,766 | Chromium desktop, Chromium as a Pixel 5 | 222 |
| [cookbook/web](../../../cookbook/web/playwright.config.ts) | 25 | 109 | 2,273 | Chromium, Firefox, WebKit, Pixel 5, iPhone 12 | 545 |
| [cahokia/web](../../../cahokia/web/playwright.config.ts) | 8 | 42 | 916 | Chromium, Firefox, WebKit, Pixel 5, iPhone 12 | 210 |
| [pane/web](../../../pane/web/playwright.config.ts) | 6 | 38 | 948 | Chromium desktop | 38 |
| [sparkhill/website](../../../sparkhill/website/playwright.config.ts) | 1 | 13 | 258 | Chromium desktop, Chromium as a Pixel 5 | 26 |
| **Total** | **102** | **433** | **about 11,500** with helpers | | **about 1,280** |

Decision 0005 counted 15 spec files and 2,100 lines on 2026-11-26. The
suite is five times that size 25 days later, so anything that needs the
tests rewritten gets more expensive every week.

### What the tests ask of the tool

Counted across the spec files and their helpers:

| Feature | Uses | What it is for |
| --- | ---: | --- |
| `expect(...)` assertions that wait and retry | 1,735 | Nearly every check |
| Locators (`locator`, `getByRole`, `getByText`, `getByLabel`) | about 1,500, of which `getByRole` 512 | Finding things the way a person or a screen reader does |
| `page.evaluate` and `addInitScript` | 156 | Reading computed styles, seeding `localStorage`, reading the tracing canvas |
| `page.route` network stubs | 93 | Sign-in, telemetry, odds and live score replies |
| `@smoke` tests | 94 | Run against the live site after a deploy, recorded as video, screenshots and a trace ([decision 0001](../decisions/0001-deploy-feedback-loop.md)) |
| `page.mouse` | 47 | Tracing letters on Blue Eel's canvas |
| `expect.poll` and `toPass` | 40 | Waiting on something only script can read |
| `waitForTimeout` (a fixed sleep) | 34 | A flakiness smell; see [hygiene](#test-hygiene) |
| `test.skip` and `test.fixme` | 29 | Mostly "only on the deployed build" or "only in one browser" |
| `@axe-core/playwright` | 26 | Accessibility scans in four projects |
| `page.clock` | 22 | Kickoff times, stale-guide notes, the leap-year test |
| A raw DevTools (CDP) session | 5 | Slow-phone CPU and network throttling in Blue Eel's speed tests |
| Picture comparison (`toHaveScreenshot`) | 0 | Not used |

Any replacement has to cover that list, or the tests that use what it
lacks have to stay on Playwright anyway.

### Where the time goes

Run in this sandbox on 2026-12-21, Bear Down's web app (the middle of the
table above):

| Step | Time | Note |
| --- | ---: | --- |
| `npm ci` | 2 s | Playwright, axe, TypeScript |
| `dx build` (cold debug Wasm build) | 79 s | 4 cores |
| 226 browser test runs, 4 workers | 95 s | 182 ran, 44 skipped themselves; median test 1.4 s, slowest 7.6 s, 331 s of test time in all |
| Blue Eel's `cargo test`, for comparison | 0.5 s | 257 tests, among them the screens run on a pretend device with no browser |

In CI the configs use 2 workers, so the browser tests take roughly twice
as long there, about 3 minutes. The CI minutes research measured the web
project jobs at 10 to 13 minutes (p50) on 2026-12-06. The rest of such a
job is installing tools (mise, Rust, `dx`, Node, the browsers), then
`cargo clippy`, `cargo build`, `cargo test` and a separate debug Wasm
build for `dx serve`. So:

- **Swapping the browser driver saves almost nothing.** The driver's own
  overhead is a small part of 1.4 seconds a test; the page load, the Wasm
  start and the app's own waits are the rest.
- **The browser download was the real pain**, and it is half fixed: the
  cache in [mise-projects.yml](../../../.github/workflows/mise-projects.yml)
  keeps Chromium-only projects off the slow Ubuntu mirror, but Cookbook
  and Cahokia still install Firefox and WebKit with about 180 system
  packages ([issue](../../../issues/ci-cache-playwright-browsers.md)).
  That install once took 47 minutes, which is why project jobs carry a
  90-minute limit against CI-103's 30.
- **Running fewer browser tests, and fewer engines per pull request, is
  what moves the number.** Cookbook runs every test five times.

### What it costs

The repo is public, so runner minutes are $0 today. Private on GitHub Free
they would be $0.006 a Linux minute past 2,000 a month. At that price one
12-minute web project job is about 7 cents, and 1,000 of them a month are
about $72. GitLab Free's 400 minutes would cover 33 such jobs. Playwright
itself, the browsers and axe are free and need no account.

The other cost is upkeep of a second language: six `package.json` files
with lockfiles and `tsconfig.json`, Dependabot bumps for each, CodeQL's
JavaScript scan, and 11,500 lines that none of our Rust quality, coverage
or clippy rules see.

Node does not leave with Playwright. 27 projects install `npm:wrangler`
through mise to build and deploy Workers, so Node stays in CI and in the
toolchain whatever we choose here.

## Would rustwright be an improvement?

Two unrelated projects use the name.

### Skyvern's rustwright

[Skyvern-AI/rustwright](https://github.com/Skyvern-AI/rustwright) is "a
Rust rewrite of Playwright": a Rust engine that speaks the DevTools
protocol to Chromium with no Node driver process, launched in 2026 by a
company that sells hosted browser sessions for AI agents. About 1,000
stars. Its main binding is Python; the README calls the project "early
alpha" and says "full behavioral parity not yet proven". The Rust crate is
[`rustwright` 0.3.2](https://crates.io/crates/rustwright), published
2026-12-15 with about 1,100 downloads, listed with the other "alpha"
bindings that "expose a small API".

We built a trial against it in the sandbox: a 30-line program that opens a
page, clicks a button twice, reads the count and takes a screenshot. It
worked with the sandbox's own Chromium, with no Node, in 1.07 seconds; the
cold build took 79 seconds and pulled 166 crates. Reading the crate's
source and running that trial showed the gaps:

| We need | Rustwright's Rust crate 0.3.2 |
| --- | --- |
| Firefox and WebKit | No. "Firefox and WebKit error explicitly", and the roadmap says they are "not planned" |
| Role locators (`getByRole`, 512 uses) | No. `role=button[name="Add one"]` failed as "not a valid selector"; the crate takes CSS, `text=` and XPath strings |
| Locator objects and retrying `expect` assertions (1,735 uses) | No. Methods take a selector string and return a value once; the README says "routing, tracing, and locators are Python-only for now" |
| Network stubs (`route`, 93 uses) | Not in the Rust API |
| Fake clock, init scripts, device, touch and media emulation | Not in the Rust API (viewport size only) |
| Trace, video and an HTML report (decision 0001's evidence) | No. Screenshots only |
| A test runner: parallel workers, retries, projects, a web server to start | No. We would write one |
| Accessibility scans | Only by injecting axe's script ourselves |
| No surprise network calls | It posts an `engine_launched` event to PostHog on every launch and keeps an install ID in `~/.cache/rustwright`, unless `DISABLE_TELEMETRY` or `DO_NOT_TRACK` is set. Our sandbox proxy refused the call during the trial |

Its speed claim (2.6 times faster than Playwright's Python binding, on a
22-field form) is the vendor's own, and its README adds that Playwright
was faster to start and connect. Either way it measures driver overhead,
which is not where our minutes go.

It is built for agents filling in forms on other people's sites, not for
testing our own. It is on the tech radar as Hold for tests.

### rsasaki0109's rustwright

[rsasaki0109/rustwright](https://github.com/rsasaki0109/rustwright) is a
different crate with the shape we would want: no Node, installed Chrome
over the DevTools protocol and installed Firefox over WebDriver BiDi,
auto-waiting locators with `get_by_role`, `route` and `mock`, retrying
`expect` matchers, tracing, and a `#[rustwright_test]` macro that makes
ordinary `cargo test` tests. But it is v0.1.0 from October 2026 with 3
stars and 41 commits by one author, it is not on crates.io, and it has no
WebKit, no fake clock, no video and no device emulation. Betting 433 tests
on it would be betting on one person's spare time. Worth reading again in
six months.

### The other Rust options

| Option | What it is | Why not now |
| --- | --- | --- |
| [playwright-rs](https://github.com/padamson/playwright-rust) 0.22 | Rust bindings to the real Playwright server, the way the Python, Java and .NET bindings work. All three engines, routing, tracing. About 350,000 downloads, pre-1.0 | The strongest candidate, so the decision proposes a one-spec trial. But it is not Node-free: its build script downloads Playwright's driver, about 130 MB with its own Node inside. And it has no test runner: no HTML report, projects, retries or web server |
| [thirtyfour](https://crates.io/crates/thirtyfour) and [fantoccini](https://crates.io/crates/fantoccini) | Rust WebDriver clients, both maintained (releases in November 2026) | As in decision 0005: a driver binary that must match the browser's version, no WebKit on Linux, no clock, no trace or video. thirtyfour has started typed BiDi bindings |
| [chromiumoxide](https://crates.io/crates/chromiumoxide), [headless_chrome](https://crates.io/crates/headless_chrome) | Rust DevTools-protocol clients | Chromium only, and everything above the protocol (waiting, assertions, runner, report) is ours to write |
| WebDriver BiDi from Rust | The cross-browser standard | [Safari still does not support it](https://caniuse.com/wf-webdriver-bidi), and the Rust clients are early |
| `wasm-bindgen-test` in a headless browser | Runs Rust tests inside a real browser | Needs the same version-matched driver binaries as WebDriver; good for one module's browser calls, not for whole-app flows |

Decision 0005's trigger to look again was "a Rust WebDriver BiDi client
[that] can do auto-waiting, network stubs and screenshots against Chrome
and Firefox". The second rustwright nearly meets it on paper. Nothing
meets it with the maturity to carry our suite.

## Rust instead of TypeScript: what it would and wouldn't buy

What Rust tests would give us:

- **One toolchain.** No `package.json`, lockfile or `tsconfig.json` per
  app, fewer Dependabot bumps, and the tests fall under clippy, the code
  quality ratchet and `cargo fmt`.
- **Shared types.** Network stubs in the specs re-declare the shape of
  each API reply by hand in TypeScript. A Rust test would build them from
  the app's own `serde` types, so a stub could not drift from the API.
  The persona tests already reach into Rust by starting the `test-tenant`
  binary from TypeScript.
- **Coverage.** Lines a Playwright test exercises count for nothing in
  COV-001. Lines a Rust test exercises do.
- **They run everywhere.** `cargo test` works in every sandbox and git
  hook. The browser tests skip themselves wherever `dx` or a browser
  can't be installed.

What it would cost if the browser tests themselves moved to Rust today:

- Rewriting 11,500 lines against a less complete API, with no trace
  viewer, no video and no HTML report unless we build them.
- A compiled test binary: every test edit is a compile, where a
  TypeScript spec starts at once.
- Playwright in TypeScript is what agents write best, because it is what
  most of the world's examples are written in. Agents write all our tests.

Both lists point the same way: get the Rust benefits from the tests that
need no browser at all, and keep the mature tool for the ones that do.

## What needs a real browser

A rough count, by searching each test's body for what it uses. Helpers
hide some uses, so treat the numbers as a guide:

| What the test needs | Tests | Needs a browser? |
| --- | ---: | --- |
| Only reads what the page renders (text, links, headings, classes) | 156 (36%) | No. A Rust test can render the component and read the markup |
| Clicks, types or presses keys, then reads what rendered | 87 (20%) | Mostly no. Blue Eel's pretend device presses buttons and fills fields in Rust |
| Layout, computed CSS, viewport sizes, color scheme | 71 | Yes |
| Network: stubs, API calls, the Worker with a signed-in persona | 79 | Yes, or a Rust test of the Worker under `wrangler dev`, which several projects have |
| Saved state (`localStorage`, cookies) | 30 | Often no: the pretend device answers storage scripts from a table |
| Pointer drawing on the canvas | 23 | Yes |
| Fake clock | 17 | Often no: pass the time in |
| Accessibility scan (axe) | 14 | Yes |
| Content security policy | 6 | Yes |

The pattern for the "no" rows exists:
[`test_device.rs`](../../../sparkhill/blue_eel/src/test_device.rs) and
[`test_targets.rs`](../../../sparkhill/blue_eel/src/test_targets.rs), 313
lines, run a screen in Dioxus's `VirtualDom`, answer its JavaScript from a
table and press elements by their words. Cahokia, Cookbook's management
app, `auth_sdk`'s access UI and the design system already depend on
`dioxus-ssr` for tests of their own. Bear Down and Cookbook have the most
render-only browser tests (45 and 52) and no such harness.

Its downside: it leans on Dioxus internals (the event converter, the
`Document` trait), so a Dioxus upgrade can break the harness in one place.
That is a reason to keep it in one shared crate instead of copying it.

## Mobile gaps

"Mobile" means three things here.

**1. Our web apps on phones and tablets.** This is how every product
reaches a phone today, and where the gaps matter most.

- *Engine.* Every browser on an iPhone or iPad runs on WebKit. Only
  Cookbook and Cahokia test in WebKit. Blue Eel, Bear Down, pane and the
  Sparkhill site set `PLAYWRIGHT_BROWSERS = "chromium"`, and their "Mobile
  Chrome" project is desktop Chromium at a phone's size with a phone's
  user agent. That catches layout at 393 pixels wide. It cannot catch a
  Safari-only bug.
- *Touch.* [SPRK-007](../../../sparkhill/docs/requirements.md) says
  "Learners trace with a finger on a tablet or phone". The tracing helper
  ([`trace.ts`](../../../sparkhill/blue_eel/e2e/trace.ts)) draws with
  `page.mouse`, so the app's touch path, palm and multi-finger handling
  and the browser's own scroll and zoom gestures are never exercised. One
  spec sets `hasTouch`; none sends a touch.
- *Real devices.* Playwright's WebKit is its own Linux build, not Safari,
  and nothing free automates Safari on a real iPhone: Safari's driver
  needs a Mac, and real-device runs are sold by device farms. Installing
  to the home screen (SPRK-007) is checked only by reading the manifest.
  The honest free ceiling is WebKit nightly plus a short playtest on a
  real phone when a touch feature ships.

**2. Native Dioxus apps.** [cahokia/mobile](../../../cahokia/mobile) (iOS
and Android) is never built in CI and never launched by a test; the
[issue](../../../issues/nightly-job-builds-cahokia-mobile-android.md) for
a nightly emulator screenshot has been open since 2026-11-26. Its screens
are checked only through the shared `ui` crate in the web build.

**3. The games' Android builds.** The weekly downloads workflow builds an
APK for each Bevy game and nothing installs or starts it. The first
person to launch one was Jim, and it
[failed on his Pixel 8](../../../controlled_chaos/issues/android-apk-fails-on-pixel-8.md).
A Bevy game draws to one surface, so tools that find buttons by
accessibility labels have nothing to hold; the useful check is "it
installs, starts, draws a frame and doesn't crash".

GitHub's Linux runners have had hardware acceleration for the Android
emulator [since April 2024](https://github.blog/changelog/2024-04-02-github-actions-hardware-accelerated-android-virtualization-now-available/),
so an emulator smoke test needs no Mac. It can be driven with `adb`
(install, start, `screencap`, `logcat`) from a `chores` command in Rust,
with no Appium, Node or Python. iOS native needs macOS runners, billed at
ten times Linux, and stays out.

Controlled Chaos and Cahokia are not priority products, so 2 and 3 are
backlog. Gap 1 touches Blue Eel and Bear Down, which are.

## The standards as written

- [testing.md](../testing.md) says to run `npm test` "after starting the
  dev server"; the config starts it. It shows an "SSG
  bundle" test pattern for a file (`ssg-bundle.spec.ts`) that no longer
  exists, names Jest and Vitest though no project uses either, and puts
  specs in `tests/` while Blue Eel and the Sparkhill site use `e2e/`.
- It says "UI changes require end-to-end tests" with no rule for when a
  browser is needed, so the default for any UI change has been a new
  browser test.
- Nothing says which browsers a project runs. Two apps run five, three
  run two sizes of one, one runs one.
- The six configs repeat the same `synthetic()` user agent helper, the
  same timeouts, workers, retries and evidence settings. Each fix (the
  sandbox Chromium path, the build-first step) was made six times.
- Decision 0005 chose `CHROME_PATH` and `channel: 'chrome'`; what was
  built is `PLAYWRIGHT_CHROMIUM_PATH` and a browser cache. Its two issue
  files are still open against the old design, and the tech radar still
  lists "Playwright on a system browser" as Assess with "none yet".
- `ubuntu-24.04` is pinned in CI with the comment "Playwright 1.57 has no
  browser builds for 26.04 yet"; we are on 1.66 and nobody has re-checked.
- [typescript.md](../typescript.md)'s Playwright template includes
  `tests/**/*.ts` only.

### Test hygiene

- 34 `waitForTimeout` calls (Cahokia 12, Cookbook 11, Blue Eel 8, Bear
  Down 3). A fixed sleep is either too short on a slow runner or wasted
  time on a fast one.
- CI retries every failed test once and nothing records which tests
  needed the retry, so a flaky test stays invisible until it fails twice.
- Browser tests run against `dx serve`'s debug build, not the release
  bundle we deploy. Tests of first paint, prerendered markup and load
  speed skip themselves unless pointed at a deployed site, so a pull
  request never runs them.

## What to change

The decision proposes these; each is an issue file.

| Change | Why | Issue |
| --- | --- | --- |
| Rule: a browser test must need a browser. Everything else is a Rust test | Half the suite; milliseconds instead of seconds; counts for coverage; runs in every sandbox | [testing-md-e2e-rules](../../issues/testing-md-e2e-rules.md) |
| Lift Blue Eel's pretend device into a shared test crate | One harness to fix on a Dioxus upgrade, and Bear Down and Cookbook can use it | [shared-pretend-device-crate](../../../design_system/issues/shared-pretend-device-crate.md) |
| Move Bear Down's and Cookbook's render-only browser tests to Rust | 45 and 52 tests, the two largest sets | [bear_down](../../../bear_down/issues/render-only-browser-tests-to-rust.md), [cookbook](../../../cookbook/issues/render-only-browser-tests-to-rust.md) |
| One shared Playwright config and one browser matrix: Chromium at desktop and phone size on pull requests, WebKit and Firefox nightly, for every web app | Ends the drift, gives four apps WebKit, and cuts Cookbook's and Cahokia's pull request runs by 60% | [shared-playwright-config-and-matrix](../../issues/shared-playwright-config-and-matrix.md) |
| Trace Blue Eel with touch, and run its tracing tests in WebKit nightly | SPRK-007 is about fingers on tablets | [blue-eel-trace-with-touch](../../../sparkhill/issues/blue-eel-trace-with-touch.md) |
| No fixed sleeps; list tests that passed only on retry | Flakiness we can see | [e2e-no-fixed-waits-and-flaky-list](../../../chores/issues/e2e-no-fixed-waits-and-flaky-list.md) |
| Trial: run one app's browser tests against its release bundle | Tests what ships and un-skips the first-paint tests, if the build time allows | [e2e-against-release-bundle-trial](../../issues/e2e-against-release-bundle-trial.md) |
| Trial: port one spec to playwright-rs and report | The only Rust driver that could carry the suite; Jim chose to run it first, as priority work (2026-12-21), to learn soon whether the browser layer could move too | [playwright-rs-one-spec-trial](../../issues/playwright-rs-one-spec-trial.md) |
| Android emulator smoke test for the games' APKs and cahokia mobile | Nothing launches them today | [android-emulator-smoke](../../../issues/android-emulator-smoke.md) |

Not proposed: replacing Playwright now, a paid device farm (no real
learners yet; price it when there are), picture-comparison tests (none
today, and they need a pinned rendering environment), and iOS native
tests.

## Sources

Repo files are linked above. Outside sources, read 2026-12-21:
[Skyvern-AI/rustwright](https://github.com/Skyvern-AI/rustwright) (README
and the published 0.3.2 crate source),
[rsasaki0109/rustwright](https://github.com/rsasaki0109/rustwright),
[padamson/playwright-rust](https://github.com/padamson/playwright-rust),
crates.io's listings for each crate named,
[caniuse: WebDriver BiDi](https://caniuse.com/wf-webdriver-bidi),
[Playwright's Android class](https://playwright.dev/docs/api/class-android)
("experimental"), and
[GitHub's changelog](https://github.blog/changelog/2024-04-02-github-actions-hardware-accelerated-android-virtualization-now-available/)
on emulator acceleration. docs.rs was not reachable from the sandbox, so
crate APIs were read from the published source instead.
