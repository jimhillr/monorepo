# 0053: Keep Playwright for what needs a browser, and test the rest in Rust

- Status: Accepted
- Decided by: Jim (approved PR
  [#1852](https://github.com/jimhillr/monorepo/pull/1852) and chose "push
  harder toward Rust", 2026-12-21). Points 1, 8 and 9 were amended the same
  day by E2E-008 and E2E-009 in [testing.md](../testing.md#end-to-end-ui-tests-e2e-rules)
  after the [trial](../research/2026-12-e2e-ui-testing.md#the-playwright-rs-and-rustwright-trial).
  Point 7 was amended 2026-12-30, when Blue Eel's iPad app got a simulator
  test
- Date: 2026-12-21
- Deciders: Jim
- Asked by: Jim, 2026-12-21: "Can we have fable do an analysis of our
  usage of playwright? It is one of the few non rust tools we use. Would
  rustwright be an improvement? What gaps does it have? Do we have mobile
  app testing gaps? Do a deep dive into e2e UI testing standards and
  propose changes if they could improve things. Consider the cost of ci
  runners and time to test. Consider advantages of using rust native
  solutions and code rather than typescript. Try not to introduce new
  things like python."
- Research: [End-to-end UI testing](../research/2026-12-e2e-ui-testing.md)
  holds the counts, timings, the rustwright trial and the sources
- Amends: [decision 0005](0005-browser-testing.md) (keep Playwright; its
  system-browser to-dos are replaced by what was built instead)
- Related: [decision 0001](0001-deploy-feedback-loop.md) (recorded smoke
  tests), [decision 0040](0040-ci-speed-and-full-suite.md) and
  [ci.md](../ci.md) (CI speed), [testing.md](../testing.md)

## Context

Six web apps have 433 Playwright tests in 102 TypeScript spec files, about
11,500 lines, five times what decision 0005 counted 25 days ago. Jim would
like fewer non-Rust tools, and asked whether rustwright is the way.

What the research found:

- Playwright is not the slow part. Bear Down's 226 browser test runs took
  95 seconds in a sandbox; a web project's CI job takes 10 to 13 minutes,
  most of it tool installs and three compiles.
- About half the browser tests only read what a page renders, or click
  and read. Blue Eel already tests that in Rust on a pretend device with
  no browser: 257 tests in half a second.
- No Rust browser driver can carry the suite yet. Skyvern's rustwright
  crate is two weeks old, Chromium only, with no role locators, network
  stubs, fake clock, recording or test runner, and it reports to PostHog
  on launch by default. The other rustwright has the right shape but is
  one person's v0.1.0. playwright-rs is the strongest, and still ships
  Playwright's Node driver inside.
- Node stays either way: 27 projects use `wrangler`.
- Four of six apps never run in WebKit, Blue Eel's finger tracing is
  tested only with a mouse, and no native app is launched by any test.
- The six Playwright configs are near copies that disagree on browsers,
  and [testing.md](../testing.md) is out of date.

## Options

| | Less TypeScript | CI time | Loses | Work |
| --- | --- | --- | --- | --- |
| A. Leave it as it is | No; the suite keeps growing by default | Grows with the suite | Nothing | None |
| B. Move every browser test to rustwright (Skyvern's) | Yes, all of it | About the same: the driver is not where the time goes | WebKit and Firefox, role locators, stubs, clock, video, trace, report, the runner; adds default telemetry | Rewrite 11,500 lines and build a runner |
| C. Move every browser test to playwright-rs | Yes, though Node still ships inside the driver | About the same, plus a compile per test edit | The runner, HTML report, projects and retries; pre-1.0 API | Rewrite 11,500 lines and build a runner |
| **D. Browser tests only where a browser is needed, the rest in Rust; one shared config and matrix; close the mobile gaps** | About half now, by moving tests down a layer | Less: fewer browser tests, and two engines instead of five on pull requests | Nothing | A shared test crate, then project by project |

## Decision

Choose **D**.

1. **A browser test is written in Rust where a Rust driver can do it**
   (E2E-009, Jim, 2026-12-21: "use it as often as possible"). Skyvern's
   rustwright is the first choice, playwright-rs is used only for what
   rustwright lacks, and TypeScript Playwright only where both do, for
   example axe scans, the HTML report and the review deck recorder. Never
   rsasaki0109's rustwright, and Skyvern's runs with its PostHog telemetry
   off (E2E-008). Both Rust drivers go on the tech radar as Trial. Existing
   TypeScript tests stay until their app moves. The
   [pilot](../research/2026-12-e2e-ui-testing.md#the-bear-down-pilot) on
   Bear Down stopped on 2026-12-24: it works, but isn't worth the move yet.
2. **A browser test must need a browser** (E2E-001). It is for layout and
   computed style at a screen size, pointer and touch input, accessibility
   scans, the content security policy, a flow across the app and its
   Worker, and the recorded smoke tests of decision 0001. What a screen
   renders, and what a click, a field or a saved setting changes, is a
   Rust test on the pretend device, which moves from Blue Eel into a
   shared crate. New tests follow this from the day it is accepted;
   existing ones move project by project, Bear Down and Cookbook first.
3. **One browser matrix for every web app** (E2E-002). Pull requests run
   Chromium at desktop size and at phone size. Nightly CI adds WebKit at
   desktop and iPhone size, and Firefox. Cookbook and Cahokia drop from
   five engines to two on pull requests; the other four apps gain WebKit.
4. **One shared Playwright config** (E2E-003) in `standards/`, holding the
   matrix, the synthetic user agent, timeouts, retries and evidence
   settings. Each app's config names only what differs.
5. **Touch is tested where the product is touch** (E2E-004). Blue Eel's
   tracing gets a touch-driven test, and its tracing tests run in WebKit
   nightly. A feature whose requirement names a finger, a phone or a
   tablet has at least one test that sends touch input.
6. **No fixed sleeps, and flaky tests are listed** (E2E-005, E2E-006). A
   `chores` check fails a new `waitForTimeout`, with today's 34 as a
   baseline that only goes down, and Nightly CI lists every test that
   passed only on its retry.
7. **Native apps get a launch test** (E2E-007). A weekly
   job installs each APK in the Android emulator on a Linux runner,
   starts it, takes a screenshot and fails on a crash, driven by `adb`
   from a `chores` command. No Appium, no Python. An iPad or iPhone app is
   covered when its own files change, not weekly: a Rust test uses it in a
   simulator on a macOS runner, through `simctl` and the mouse, with a
   way into its page that only the test's build has
   ([Blue Eel's](../../../sparkhill/blue_eel/README.md#the-ipad-app)).
   macOS runners are free only while the repo is public.
8. **Two trials, each a report and not a rollout:** one app's browser
   tests against its release bundle instead of the `dx serve` debug
   build, and one spec ported to playwright-rs and rustwright (done
   2026-12-21, [report](../research/2026-12-e2e-ui-testing.md#the-playwright-rs-and-rustwright-trial)).
9. **Review rustwright every 30 days** (E2E-009) to see what can leave
   playwright-rs, and what can leave TypeScript, starting with the
   [January review](../../issues/rustwright-review-2027-01.md). Each
   review writes the next one's dated to-do.

The rules are in [testing.md](../testing.md#end-to-end-ui-tests-e2e-rules)
with their enforcers and status.

## Downsides

- TypeScript and Node stay for the browser layer. This decision shrinks
  that layer; it does not remove it.
- The pretend device leans on Dioxus internals, so a Dioxus upgrade can
  break it. It lives in one crate so it breaks in one place.
- A Rust test on a pretend device proves less than a browser test: no
  CSS, no real events, no real storage. A bug in how the browser lays out
  or dispatches is caught only by the browser tests that remain, so
  E2E-001 keeps one browser journey per main flow.
- Firefox and WebKit failures show up the morning after a landing, not on
  the pull request. Nightly CI turns them into `fix` issue files.
- Playwright's WebKit is not Safari on a real iPhone. A real-device farm
  is a paid vendor and is not proposed while no product has real users
  on phones; Jim prices it when one does.
- Moving tests is agent work that competes with product work: about one
  thread per app.

## Cost at scale

Runner time for one web project job is 10 to 13 minutes today (measured
2026-12-06), of which the browser tests are about 3. Moving half the tests
to `cargo test` and running two engines instead of five on pull requests
should take 1 to 2 minutes off Bear Down and Blue Eel jobs and more off
Cookbook and Cahokia, whose WebKit and Firefox install leaves the pull
request path. These are estimates: `chores forge minutes` measures the
result. Nightly CI gains WebKit and Firefox runs for four more apps, about
10 minutes a night in all.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (6 web apps, 433 browser tests) | $0: the repo is public and every tool is free with no account. If private, a web job is about 7 cents and this saves about 1 cent of each | GitLab Free's 400 minutes: a web job is 3% of a month, so browser tests stay on GitHub | The shared crate and config (2 threads), then about one thread per app to move tests, and one each for touch, the checks and the two trials |
| 5x (about 30 web apps) | $0 public. If private, about $360 for 5,000 web jobs, about $60 less than without this | The 10 GB Actions cache holds one browser set per Playwright version, shared by every app | New apps start on the shared config and crate, so no per-app setup thread |
| 100x (about 600 web apps) | $0 public. If private, about $7,200 for 100,000 web jobs on hosted runners, about $1,200 less than without this; near $0 on our own runner (forge decision 0009) | Hosted runner concurrency; the nightly WebKit and Firefox run must be split across jobs to stay under CI-103's 30 minutes | A standing check; the matrix changes in one file |

The Android emulator job adds about 10 minutes a week on a Linux runner
for today's games, $0 while public.

No new vendor and no new language. Playwright, its browsers, axe and the
Android emulator are free downloads with no account.
