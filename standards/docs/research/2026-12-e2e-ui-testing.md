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
6. **playwright-rs can carry our browser tests; Skyvern's rustwright can
   carry the simplest, and neither saves money.** Jim chose rustwright
   first, playwright-rs where it falls short, TypeScript last (E2E-009).
   The [trial](#the-playwright-rs-and-rustwright-trial) ported Bear
   Down's `times.spec.ts`: all six runs pass on playwright-rs with a
   100-line Rust runner of our own; two of the six run on rustwright. A
   test costs about half a second on every stack, so the switch saves
   about 2 seconds of start-up per CI job. With both drivers, no
   TypeScript is left, only four small scripts the pages load.
   A [pilot](#the-bear-down-pilot) on 2026-12-24 confirmed it and stopped:
   the move costs more than it gives today.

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
  packages ([issue](../../../forge/issues/ci-cache-playwright-browsers.md)).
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

Not for use (Jim, 2026-12-21; E2E-008 in [testing.md](../testing.md)).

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

## The playwright-rs and rustwright trial

The one-spec trial ([decision 0053](../decisions/0053-e2e-ui-testing.md),
point 8) ran on 2026-12-21 in a cloud sandbox (4 cores, 15 GB), after
Jim's choice to push harder toward Rust. Jim then asked two more things
the same day: whether we could run Rust tests on playwright-rs with
rustwright as their runner, keeping TypeScript Playwright only where both
lack something, and to measure the cost savings directly, alpha software
allowed. This section answers all three.

Bear Down's [`times.spec.ts`](../../../bear_down/web/tests/times.spec.ts)
was ported, since it uses a network stub, a fake clock, locators filtered
by text and both projects (desktop Chrome and a Pixel 5). It has three
tests, so six runs. The ports were two crates kept out of the Bear Down
workspace and were not committed: the repo's checks refuse the rustwright
crate's git dependency (`cargo deny` sources) and the trial crates'
missing lint tables (LIN-001, LIN-002), and a record is not worth
exceptions. The runner is described below so the pilot can rebuild it.
All stacks drove the same Chromium build and the same `dx serve` debug
build of the app, so only the test layer differed. CI was not run, so
the CI figures below are worked out from sandbox timings, and say so.

### What ported

| | TypeScript Playwright 1.66.1 | playwright-rs 0.22.0 | rsasaki0109's rustwright 0.1.0 and its runner |
| --- | --- | --- | --- |
| Runs that ported | 6 of 6 (the original) | 6 of 6, all pass, 5 runs in a row | 2 of 6: only the smoke test |
| Lines, not counting comments | 132: spec 40, `app.ts` 39, config 36, global setup 17 | 207: spec 61, shared helpers and runner 146 | 49 |
| Runner | Playwright Test | `cargo test`, plus the 100-line runner below | `#[rustwright_test]` makes each test a `cargo test` test |
| Build | `npm ci` 1.1 s, 61 MB of `node_modules` | 157 crates: 32 s cold with crates cached, 42 s with downloads, 0.5 s after a test edit; `target/` 525 MB (925 MB with debug info) | 65 crates, 18 s cold with downloads, `target/` 489 MB |
| What runs the browser | Node 24 and Playwright's server | The same Playwright server (1.65.2), under the Node 26 the crate downloads: 37 MB, 158 MB unpacked | Rust only, over the DevTools protocol: no Node |

The two clock tests could not be written on rustwright: its Chrome page
has no init script, no clock and no way to send a DevTools command of our
own. Its route stub can't set headers, so not the
`access-control-allow-origin` the TypeScript stub sends; its runner's
locator has no `all()`, no chained locator and no filter by text; there
is no regex matcher, so the kickoff check reads the text once instead of
retrying; and the runner sets the browser only from environment
variables, so it can't set a user agent, touch or launch flags. Running as
root (the sandbox), Chrome refused to start without `--no-sandbox` and
needed a wrapper script. Launched without Playwright's flags, Chrome also
called Google's component updater (`redirector.gvt1.com`) six times a
run, which the sandbox proxy refused. The project has had no commit since
v0.1.0 on 2026-10-10 and is still not on crates.io. Skyvern's rustwright
is still 0.3.2.

### Speed

Seconds, three runs each; "start" is the fixed cost before the first
test, the rest is about 0.5 seconds a test on every stack:

| Stack | 6 runs, 4 in parallel | 6 runs, one at a time | 2 smoke runs, one at a time | Start |
| --- | ---: | ---: | ---: | ---: |
| TypeScript Playwright (its own clock) | 4.5 to 5.0 | 5.4 to 6.2 | 3.5 to 3.7 | about 2.6: config, TypeScript and the global setup's page load |
| playwright-rs, driver and browser started per test (`cargo test` or `cargo nextest`) | 2.7 to 2.9 | 5.7 to 6.3 | 1.9 to 2.1 | about 0.9 every test |
| playwright-rs, one browser per test binary (the trial runner) | 2.4 to 2.7 | 3.3 to 3.7 | 1.5 to 1.7 | about 0.6 once |
| rustwright's runner (smoke test only) | 0.9 to 1.3 (2 runs) | | 1.6 to 1.9 | about 0.3 every test |

The page load, the Wasm start and the app's own waits are the test; the
driver is a rounding error, as the research above expected. Starting a
driver and browser for every test, which is what both `cargo nextest`
(one process a test) and rustwright's runner do, costs more per test than
TypeScript does once the suite is bigger than a handful of tests. Sharing
one browser per test binary fixes that.

### The gaps in playwright-rs

What playwright-rs has, because it is the same Playwright server: role
locators, `filter` by text, retrying assertions, `route` and `fulfill`
with headers, the fake clock, init scripts, device descriptors (Pixel 5,
iPhone 12), touch, a DevTools session, video, traces and all three
engines. The trial used locators, filters, assertions, route, clock,
devices and traces; the rest were read in the crate's source, not run.

What it lacks or does differently, as found:

- **Assertions are not Playwright's.** Each `expect` is a Rust loop that
  polls every 100 ms, not the server-side `expect` the TypeScript runner
  uses, and they can differ: `to_have_text` reads `innerText` where
  TypeScript reads `textContent`. The "Played" pill sits in a closed
  `<details>`, so its `innerText` is empty and the ported test failed
  until a 15-line `textContent` helper replaced the matcher. A port must
  re-check each matcher it uses, not only translate it.
- **No runner.** No web server to start, projects, retries, tags such as
  `@smoke`, global setup, HTML report or UI mode. The trial's runner
  (below) covers all but the report and UI mode.
- **The driver download needs the network while compiling, and fails
  quietly.** The build script fetches Node and `playwright-core` into
  `~/.cache`. In the sandbox it failed on the proxy's certificate
  (`UnknownIssuer`), only warned, and the tests then failed at launch.
  Fetching the same two files with `curl` and setting
  `PLAYWRIGHT_DRIVER_PATH` worked. GitHub's runners should download it
  directly; not checked, since CI didn't run.
- **It trails Playwright by a release.** 0.22.0 pins 1.65.2 (Chromium
  revision 1255) while our specs use 1.66.1, so a job running both needs
  two browser builds in its cache.
- **Accessibility scans** have no `@axe-core/playwright`: a Rust test
  would add axe-core's script to the page and run it with `evaluate`.
- Smaller: `page.locator` no longer awaits as the README shows, and a test
  crate inside an app's folder triggers `dx serve`'s rebuild on every
  edit, so the test crate belongs outside the app's folder.

Could the stubs be built from the app's own `serde` types? Partly. The
times spec's only stub, the telemetry Worker, has no body. The live
scores stub does: its types (`LiveGame` in `bear_down/web/src/live.rs`)
only `Deserialize` and live in the Wasm crate, so they would move to
`bear_down_core` and gain `Serialize` first. The record and stats types in
`bear_down_core` already have both.

### Rustwright as the runner for playwright-rs?

No. Rustwright's runner is real: `#[rustwright_test]` turns an async
function into a `cargo test` test, with retries (`RUSTWRIGHT_RETRIES`),
shards (`RUSTWRIGHT_SHARD`), Chrome or Firefox, and a fresh browser for
every test. But it hands each test a rustwright page, so it can't run a
playwright-rs test, and its retry and shard loop is about 100 lines.

The trial wrote that runner for playwright-rs instead, in 100 lines of
the test crate's shared module:

- one Playwright driver and one Chromium per test binary, a fresh context
  per test;
- a macro that runs each test body on desktop Chrome and a Pixel 5 with
  `jimhillr-evals` in the user agent (EVL-005);
- `E2E_RETRIES` retries, a `FLAKY` line on stderr for a test that passed
  only on retry (the list E2E-006 asks for), and a trace zip of every
  failed attempt in `target/e2e-traces/`, which opens at
  trace.playwright.dev with nothing installed.

`cargo nextest` adds JUnit output and partitions, but runs every test in
its own process, so each test pays for its own driver and browser. Plain
`cargo test` with the shared browser is faster, and the evals CLI already
reads `cargo test` output (`evals/cli/src/reports.rs`), so the evals and
requirement reports need no change either way.

Rustwright as a second engine beside playwright-rs adds nothing
playwright-rs lacks; its one advantage is running without Node, and it
can't run the tests that need the clock or a full stub.

### What would still need TypeScript Playwright

With playwright-rs and a runner like the trial's, measured against
[what the tests ask of the tool](#what-the-tests-ask-of-the-tool):

1. **Accessibility scans** (26 uses of `@axe-core/playwright`), until a
   Rust helper injects axe-core and reads its results.
2. **Playwright's HTML report, UI mode and code generator.** Nothing in
   Rust. Traces still open at trace.playwright.dev.
3. **Any matcher a port finds behaving differently,** like `to_have_text`
   above, until it has a Rust helper or an upstream fix.

Nothing else on that list is missing. Node is not gone either way: it
ships inside playwright-rs's driver, and 27 projects install `wrangler`
through it.

### Cost, before and after

Per Bear Down web CI job, from the sandbox timings (CI was not run):

| Step | TypeScript today | playwright-rs and the trial runner | Change |
| --- | --- | --- | --- |
| Node | Node 24 through mise | Node 26 inside the 37 MB driver, cacheable | About the same |
| Packages or build | `npm ci`, about 1 s | Compile the test crate: 32 to 42 s cold, about 1 s from the Rust cache, which grows by 0.5 to 0.9 GB | +30 to 40 s cold, about 0 warm |
| Browsers | Chromium from the Actions cache | The same, at Playwright 1.65's revision | 0, or a second cache entry while both stacks run |
| Start | about 2.6 s | about 0.6 s | −2 s |
| 226 test runs | about 0.5 s each, 2 workers | the same | 0 |
| **The job** | 10 to 12 minutes | | **−2 s warm, +30 to 40 s cold** |

In money: the repo is public, so $0 today and $0 after. Private at
GitHub's $0.006 a Linux minute, 2 seconds is $0.0002 a job, so about
$0.20 a month at 1,000 web project jobs. The cold compile, when the
cache misses, costs about $0.004 a job.

The savings Jim asked about come from running fewer browser tests, not
from the language that drives them. Bear Down's 45 render-only browser
tests, run in two projects at about 1.4 seconds each in the full suite
with 2 CI workers, are about a minute a CI job; as Rust tests on the
pretend device they take milliseconds (decision 0053, point 2). Cookbook
dropping from five engines to two on pull requests (point 3) cuts 60% of
its browser runs. Either is worth more than any driver change.

### Skyvern's rustwright first (Jim, 2026-12-21)

Jim decided after the trial to use Skyvern's rustwright as often as
possible, playwright-rs only where rustwright can't do the job, and
TypeScript Playwright last. Three layers make that work:

1. **Runner:** finds the tests, runs them in parallel, retries them and
   reports. Ours would be `cargo test` with a small shared runner crate,
   like the trial's.
2. **Driver:** the library a test calls to open pages, click, read and
   stub. Skyvern's rustwright speaks the DevTools protocol to Chromium
   from Rust, with no Node. playwright-rs drives Microsoft's Playwright
   server, which runs on Node.
3. **Browser:** Chromium, Firefox or WebKit.

The two drivers are alternatives, not a driver and a runner, so one
runner can host both: each test asks the runner for a rustwright page,
or for a playwright-rs page when it needs what rustwright lacks. A single
test can't mix them on one page, because each driver has its own page
type. rsasaki0109's runner could only host its own engine, which is why
it couldn't run playwright-rs tests; it is not for use anyway (E2E-008).

The smoke test of `times.spec.ts` ran on Skyvern's rustwright 0.3.2 too,
with `DISABLE_TELEMETRY=1`: both runs pass, in 1.0 to 1.4 seconds in
parallel and 1.5 seconds one at a time, about the same as playwright-rs.
The user agent came from a Chrome launch flag and the phone size from
`set_viewport_size`; waiting for the app and reading every kickoff time
were `evaluate` calls in a polling loop, since the crate has no locators
or retrying assertions. 128 crates, 46 seconds cold with downloads. Its
API is blocking, not async, and acts on selector strings.

What each fallback is for, and what would let it go:

| Fallback | Needed today for | Gone when Skyvern's Rust crate has |
| --- | --- | --- |
| playwright-rs | Network stubs (93 uses), the fake clock (22), init scripts that seed storage before the page loads, device emulation beyond a window size (a phone's user agent, `isMobile`, touch: every phone-project run), pointer paths for tracing (23 tests; the crate has only drag-and-drop between two elements), a DevTools session (5), Firefox and WebKit (the E2E-002 nightly runs), traces and video for the `@smoke` evidence (decision 0001) | `route` and `fulfill`, a clock, init scripts, device and touch emulation, a mouse and touch API, Firefox and WebKit, traces or video. Role locators and retrying assertions can live in our runner instead |
| TypeScript Playwright | Accessibility scans with `@axe-core/playwright` (26 uses), the persona fixture in `auth_sdk`, the review deck demo recorder, the HTML report and UI mode | A Rust axe helper (axe-core's script run through `evaluate`, on either driver), the persona fixture calling `test-tenant` from Rust, the recorder on playwright-rs's video, and the runner's own report |

Jim also asked (2026-12-21) that rustwright be re-reviewed every 30 days
to see how much of playwright-rs it can replace: E2E-009 in
[testing.md](../testing.md), with the first review a dated
[to-do](../../issues/rustwright-review-2027-01.md) for 2027-01-20.

### Browser coverage

| Driver | Chromium | Firefox | WebKit (Safari's engine) | Phone emulation |
| --- | --- | --- | --- | --- |
| Skyvern's rustwright 0.3.2 (Rust) | Yes | No ("not planned") | No ("not planned") | Window size only; a user agent through a launch flag; no touch or `isMobile` |
| playwright-rs 0.22 | Yes | Yes | Yes | Full device descriptors: size, scale, user agent, `isMobile`, touch |
| TypeScript Playwright 1.66 | Yes | Yes | Yes | The same |

Which apps test which browsers today:

| App | Chromium desktop | Chromium as a phone | Firefox | WebKit desktop | WebKit as an iPhone |
| --- | --- | --- | --- | --- | --- |
| Blue Eel | Yes | Yes (Pixel 5) | No | No | No |
| Bear Down | Yes | Yes (Pixel 5) | No | No | No |
| Cookbook | Yes | Yes (Pixel 5) | Yes | Yes | Yes (iPhone 12) |
| Cahokia web | Yes | Yes (Pixel 5) | Yes | Yes | Yes (iPhone 12) |
| pane | Yes | No | No | No | No |
| Sparkhill site | Yes | Yes (Pixel 5) | No | No | No |

So no, coverage is not full: four of six apps never run in Firefox or
WebKit, and no app runs in real Safari or on a real phone, which nothing
free can automate. E2E-002 (Chromium on pull requests, Firefox and WebKit
nightly for every app) closes the engine gap once its
[issue](../../issues/shared-playwright-config-and-matrix.md) lands, and
WebKit is the reason playwright-rs, or TypeScript Playwright, stays in
the stack: Skyvern's rustwright doesn't plan to support it.

### TypeScript and JavaScript left in the repo

Jim asked (2026-12-21) whether any TypeScript would be left with
rustwright and playwright-rs. Counted on `main` that day: 135 tracked
`.ts`, `.js` and `.mjs` files, about 13,000 lines, plus 7 `package.json`
files with 7 lockfiles and 7 `tsconfig.json` files.

| Files | Count | Lines | What replaces them | Left |
| --- | ---: | ---: | --- | --- |
| Playwright specs (`*.spec.ts`) | 103 | 10,733 | Rust tests: the pretend device for render-only tests (E2E-001), rustwright or playwright-rs for the rest | None |
| Configs and global setups | 11 | 647 | The shared Rust runner | None |
| Test helpers (`tests/*.ts`, `e2e/*.ts`, `auth_sdk/token_check/playwright/persona.ts`) | 12 | 923 | Runner helpers in Rust; the persona fixture calls `test-tenant` directly | None |
| Sparkhill site's static server for tests (`e2e/serve.mjs`) | 1 | 57 | A few lines of Rust in the runner | None |
| Review deck demo recorder (`docs/reviews/demo-recorder`, 4 files) | 4 | 501 | A Rust recorder on playwright-rs's video | None |
| Scripts the pages load before the Wasm app starts: `design_system/js/theme.js` (the saved theme before first paint), `sparkhill/blue_eel/public/assets/first-paint.js`, `bear_down/web/public/stale.js` | 3 | 100 | Nothing: they must run before the Wasm arrives, as files so the CSP needs no `unsafe-inline`. They could be generated from Rust at build time, but would still ship as JavaScript | 3 small JavaScript files |
| Cookbook's PostHog loader (`cookbook/web/public/posthog.js`) | 1 | 88 | Nothing while Cookbook uses PostHog session replay; it is PostHog's snippet | 1 JavaScript file |

Test code is 12,861 of the 13,049 lines; the page scripts are 188.
Worker code is Rust already (`worker-build`), and JavaScript also lives
inside Rust strings passed to `evaluate` or `eval`, which stays in any
driver.

So with both drivers carrying the browser tests: **no TypeScript**, and
**four small JavaScript files** that run in the page itself. Node stays
on the machine for `wrangler` (27 projects) and inside playwright-rs's
driver until rustwright can replace it.

### What it means

- **Skyvern's rustwright runs what it can now,** which is a page load
  and reading what rendered in Chromium; its telemetry is always off
  (E2E-008). Jim decided (2026-12-21) that we use Skyvern's, never
  rsasaki0109's, and that our runners deny all egress unless it is
  explicitly allowed, which is designed in its own work. Skyvern's 0.3.2
  posts to `us.i.posthog.com` and stops when `DISABLE_TELEMETRY`,
  `RUSTWRIGHT_DISABLE_TELEMETRY` or `DO_NOT_TRACK` is set to anything but
  `0` or `false` (`rustwright-core`'s `telemetry.rs`).
- **playwright-rs carries the rest** in Rust: everything we use is there,
  with a small runner of our own. The price is a port of about 11,500
  lines with matchers re-checked one by one, and a pre-1.0 crate that
  trails Playwright by a release. It moves Node out of our files, not off
  the machine.
- **It saves time and money only at the edges.** The move is worth making
  for one language, shared types and coverage, not for CI minutes.
- The next step was a pilot on Bear Down. It ran on 2026-12-24 and
  stopped: [the Bear Down pilot](#the-bear-down-pilot).

## The Bear Down pilot

Run on 2026-12-24 in a cloud sandbox (4 cores, 15 GB). **It works, and it
isn't worth moving the tests yet, so the pilot stops and Bear Down's browser
tests stay in TypeScript.** No code landed. CI was not run: the CI figures
below are worked out from sandbox timings.

What was built: a test crate outside `bear_down/web`, with one runner over
both drivers (one Chromium per test binary on playwright-rs, a desktop and
a Pixel 5 run of each test, retries with a `FLAKY` line, a trace of each
retry), and eight tests ported from `menu.spec.ts`, `standings.spec.ts` and
`footer.spec.ts`. One ran on Skyvern's rustwright, seven on playwright-rs.
All 16 runs passed in each of ten full runs.

| | TypeScript today | Rust pilot | Change |
| --- | ---: | ---: | --- |
| The same 16 runs, 2 workers as in CI (average of 3) | 8.3 s | 6.4 s | 2 s less, once per job: it is start-up, not time per test |
| Install or compile, cold | `npm ci`, about 1 s | 46 s, plus 22 s for clippy | about 68 s more |
| Compile after a test edit | none | about 1 s | |
| Packages | 4 in `package.json` | 219 crates | |
| Build folder | | 814 MB, 243 MB compressed | 2.4% of the 10 GB Actions cache |
| Lines for the eight tests, without comments | 132 | 214 | 62% more |
| Lines of shared helpers and runner | 99 | 264 | |

**In CI the compile would be cold every time.** `mise-projects.yml` caches
the build folders of the project and of `evals` only, so a new test crate
starts from nothing until that workflow caches it too. Per web job that is
about a minute more on a 10 to 13 minute job, to save 2 seconds. Cached, it
is about even. Money: $0 while the repo is public; private at $0.006 a
Linux minute, about $0.007 more a job, $7 a month at 1,000 web jobs.

**What moving to Rust was meant to buy, checked:**

- *No TypeScript in the app:* not reachable today. Accessibility scans need
  `@axe-core/playwright` in five of the spec files, and 47 of Bear Down's
  118 browser tests are `@smoke` tests that the deploy job runs against the
  live site. In Rust those need the test crate compiled in the deploy job
  as well. Until both have an answer, Bear Down would keep two test stacks.
- *Coverage:* none gained. A Rust browser test drives the app's Wasm in
  Chromium, so the app's lines still don't count for COV-001. Only tests on
  the pretend device count.
- *Rustwright carrying most of it:* no. Only 3 of the 32 spec files use no
  network stub, fixed clock, storage set before load or axe scan, and
  rustwright 0.3.2 has none of those. It also has no browser contexts, so
  two pages of one browser share storage and each test needs its own
  Chromium.
- *Less Node:* no change. playwright-rs still drives Playwright's own
  server on Node.

**What the pilot learned that a later try should reuse:**

- playwright-rs 0.22.0 ran on the Playwright 1.66.1 that `npm ci` already
  installs, though it pins 1.65.2. `PLAYWRIGHT_SKIP_DRIVER_DOWNLOAD=1`,
  `PLAYWRIGHT_NODE_EXE=node` and `PLAYWRIGHT_CLI_JS` pointing at
  `node_modules/playwright-core/cli.js` do it, set in the test crate's
  `.cargo/config.toml`. So no driver download in a build script and no
  second browser in the cache, which the trial above expected to need.
- Turn its default features off and `aws-lc` on: the defaults bring native
  TLS and `ring`. Rustwright still pulls in `ring`.
- It has no assertion that reads a list of texts, and no
  `toBeInViewport`; the second took a small helper.
- The runner refuses to start rustwright unless its telemetry is off
  (E2E-008).

**When to try again:** when Skyvern's rustwright has network stubs, a clock
and init scripts, or when a Rust accessibility scan exists and the deploy
job can run prebuilt Rust tests. The
[January rustwright review](../../issues/rustwright-review-2027-01.md)
checks this. Until then the Rust gain stays one layer down: a test that
needs no browser goes on the pretend device (E2E-001).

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
[issue](../../../cahokia/issues/nightly-job-builds-cahokia-mobile-android.md) for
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
with no Appium, Node or Python.

Controlled Chaos and Cahokia are not priority products, so 2 and 3 are
backlog. Gap 1 touches Blue Eel and Bear Down, which are.

### Native apps: what builds, what tests them, and the proposal

Jim asked (2026-12-21) how we test the native Android and iOS apps.

| Project | Native builds | Built in CI | Tested today |
| --- | --- | --- | --- |
| `cahokia/mobile` | iOS and Android (Dioxus in the phone's web view) | No | Its pages only, through the shared `ui` crate in the web build |
| The Bevy games with a `RELEASE_TAG` (Controlled Chaos and the others in [nightly-downloads.yml](../../../.github/workflows/nightly-downloads.yml)) | Android APK, plus a macOS desktop app | Weekly, Sundays | Nothing installs or starts them |

No project builds a game for iOS. So today nothing tests any native
build, beyond `cargo test` of the Rust code inside it.

The proposal, Rust first, no Python, no Appium:

1. **Android, every native build (E2E-007):** a `chores` command
   installs the APK in the emulator on a Linux runner with `adb`, starts
   it, waits for a frame, keeps a `screencap` and fails on a crash in
   `logcat` ([issue](../../../chores/issues/android-emulator-smoke.md)).
2. **Cahokia's pages inside the Android app:** its pages run in Android's
   WebView, which exposes the DevTools protocol over `adb forward`. Skyvern's
   rustwright can attach to it with `connect_over_cdp` and run the same
   checks as the web tests, in the real app
   ([issue](../../../cahokia/mobile/issues/android-webview-tests-over-cdp.md)).
   Bevy games draw to one surface, so they get only the launch test.
3. **iOS, Cahokia only:** a weekly job on a macOS runner builds the app
   for the iOS Simulator and a `chores` command drives `xcrun simctl`
   (boot, install, launch, screenshot, read the log for a crash). Its web
   view can't be driven: WKWebView speaks Safari's own inspector protocol,
   which no Rust driver supports
   ([issue](../../../cahokia/mobile/issues/ios-simulator-smoke.md)).

What it costs: the repo is public, so GitHub's runners are $0, macOS
included. Private, at $0.006 a Linux minute and ten times that on macOS
($0.062), the Android job at about 10 minutes for each of a handful of
apps is about $0.30 a week; one 15-minute iOS job is 150 billed minutes,
about $0.93 a week, $4 a month. At 5x the apps, about $6 and $20 a month;
at 100x, a weekly job a project no longer fits and the launch tests
would run only for apps that changed. Real phones stay out: device farms
are paid, and a short playtest on a real phone when a touch feature
ships stays the free ceiling.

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
| Rule: a browser test must need a browser. Everything else is a Rust test | Half the suite; milliseconds instead of seconds; counts for coverage; runs in every sandbox | Done 2026-12-21: [E2E-001](../testing.md#end-to-end-ui-tests-e2e-rules) is in force |
| Lift Blue Eel's pretend device into a shared test crate | One harness to fix on a Dioxus upgrade, and Bear Down and Cookbook can use it | Done 2026-12-22: [design_system_pretend_device](../../../design_system/pretend_device/README.md) |
| Move Bear Down's and Cookbook's render-only browser tests to Rust | 45 and 52 tests, the two largest sets | Bear Down done 2026-12-23: [screens.rs](../../../bear_down/web/src/screens.rs); [cookbook](../../../cookbook/issues/render-only-browser-tests-to-rust.md) |
| One shared Playwright config and one browser matrix: Chromium at desktop and phone size on pull requests, WebKit and Firefox nightly, for every web app | Ends the drift, gives four apps WebKit, and cuts Cookbook's and Cahokia's pull request runs by 60% | [shared-playwright-config-and-matrix](../../issues/shared-playwright-config-and-matrix.md) |
| Trace Blue Eel with touch, and run its tracing tests in WebKit nightly | SPRK-007 is about fingers on tablets | Touch done 2026-12-21 in [touch.spec.ts](../../../sparkhill/blue_eel/e2e/touch.spec.ts); WebKit with the [shared config](../../issues/shared-playwright-config-and-matrix.md) |
| No fixed sleeps; list tests that passed only on retry | Flakiness we can see | [e2e-no-fixed-waits-and-flaky-list](../../../chores/issues/e2e-no-fixed-waits-and-flaky-list.md) |
| Trial: run one app's browser tests against its release bundle | Tests what ships and un-skips the first-paint tests, if the build time allows | [e2e-against-release-bundle-trial](../../issues/e2e-against-release-bundle-trial.md) |
| Trial: port one spec to playwright-rs and report | Done 2026-12-21: [the trial](#the-playwright-rs-and-rustwright-trial). The pilot on Bear Down ran and stopped on 2026-12-24: [the pilot](#the-bear-down-pilot) | [rustwright-review-2027-01](../../issues/rustwright-review-2027-01.md) looks again |
| Android emulator smoke test for the games' APKs and cahokia mobile | Nothing launches them today | [android-emulator-smoke](../../../chores/issues/android-emulator-smoke.md) |

Not proposed: replacing Playwright now, a paid device farm (no real
learners yet; price it when there are), picture-comparison tests (none
today, and they need a pinned rendering environment), and iOS native
tests.

## Sources

Repo files are linked above. Outside sources, read 2026-12-21:
[Skyvern-AI/rustwright](https://github.com/Skyvern-AI/rustwright) (README
and the published 0.3.2 crate source),
[rsasaki0109/rustwright](https://github.com/rsasaki0109/rustwright)
(the v0.1.0 tag, built and run in the trial),
[padamson/playwright-rust](https://github.com/padamson/playwright-rust)
(the published 0.22.0 crate, built and run in the trial),
crates.io's listings for each crate named,
[caniuse: WebDriver BiDi](https://caniuse.com/wf-webdriver-bidi),
[Playwright's Android class](https://playwright.dev/docs/api/class-android)
("experimental"), and
[GitHub's changelog](https://github.blog/changelog/2024-04-02-github-actions-hardware-accelerated-android-virtualization-now-available/)
on emulator acceleration. docs.rs was not reachable from the sandbox, so
crate APIs were read from the published source instead.
