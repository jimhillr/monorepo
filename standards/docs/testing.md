# Testing Standards

This document defines the testing standards and requirements for all projects in this monorepo.

## General Testing Requirements

All code changes require appropriate tests. Tests should verify component behavior, logic, edge cases, and ensure that changes don't break existing functionality.

## Unit Tests

All code changes must include unit tests.

### Rust Unit Tests

- Add `#[cfg(test)]` modules with test functions
- Tests should verify component behavior, logic, and edge cases
- Run tests with `cargo test` in the project directory
- Consider using property-based testing with `proptest` or `quickcheck` for complex logic
- Risk-critical crates also keep a share of their functions under Kani proofs ([formal-verification.md](formal-verification.md), FV rules)

**Example:**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_functionality() {
        let result = my_function(42);
        assert_eq!(result, 84);
    }

    #[test]
    fn test_edge_case() {
        let result = my_function(0);
        assert_eq!(result, 0);
    }
}
```

### TypeScript/JavaScript Unit Tests

- The only TypeScript unit tests are the demo recorder's (`docs/reviews/demo-recorder`, Node's built-in `node --test`); no project uses Jest or Vitest
- Test files should be co-located with source files or in a `tests/` directory
- Run tests with `npm test`

## End-to-End UI Tests (E2E rules)

A UI change needs a test. It needs a **browser** test only when a browser
is what proves it ([decision 0053](decisions/0053-e2e-ui-testing.md),
Accepted; the counts and timings behind it are in the
[research](research/2026-12-e2e-ui-testing.md)). A browser test takes
about 1.4 seconds and runs once per browser; a Rust test of the same
screen takes milliseconds, runs in every sandbox and counts toward
coverage.

| Rule | What it says | Enforcer | Status |
| --- | --- | --- | --- |
| E2E-001 | A browser test checks something only a browser can: layout or computed style at a screen size, pointer or touch input, an accessibility scan, the content security policy, a flow across the app and its Worker, or a recorded `@smoke` test. What a screen renders, and what a click, a field or a saved setting changes, is a Rust test. Each main flow keeps one browser journey. | Review: the `code-review` skill sends back a render-only browser test | In force (2026-12-21) |
| E2E-002 | Every web app runs the same browsers: Chromium at desktop and at phone size on pull requests; WebKit at desktop and iPhone size, and Firefox, in Nightly CI as well. | The shared config ([issue](../issues/shared-playwright-config-and-matrix.md)) | Not yet |
| E2E-003 | A `playwright.config.ts` extends the shared config in `standards/` and sets only what differs for its app. | `chores` check in the audit (same issue) | Not yet |
| E2E-004 | A feature whose requirement names a finger, a phone or a tablet has at least one browser test that sends touch input, not mouse input. | Review ([first use](../../sparkhill/blue_eel/e2e/touch.spec.ts)) | Blue Eel tracing |
| E2E-005 | No fixed sleeps (`waitForTimeout`): wait for what the user would see. | `chores` check with a shrinking baseline ([issue](../../chores/issues/e2e-no-fixed-waits-and-flaky-list.md)) | Not yet |
| E2E-006 | A test that passed only on its retry is listed in the Nightly CI summary and becomes a `fix` issue file when it shows up twice in a week. | Nightly CI (same issue) | Not yet |
| E2E-007 | Every Android build we publish is installed and started in an emulator each week; the job fails on a crash and keeps a screenshot. An iPad or iPhone app is, in a simulator, when its own files change. | Weekly job ([issue](../../chores/issues/android-emulator-smoke.md)) | Not yet; Blue Eel is checked when a pull request changes its [Android](../../.github/workflows/pull-request-android-tablet.yml) or [iPad](../../.github/workflows/pull-request-ipad.yml) app, and not weekly ([to-do](../../sparkhill/issues/native-2-android-weekly.md)) |
| E2E-008 | A Rust browser driver is playwright-rs or Skyvern's rustwright ([Skyvern-AI/rustwright](https://github.com/Skyvern-AI/rustwright), the `rustwright` crate), never rsasaki0109's rustwright (Jim, 2026-12-21). Skyvern's runs with its PostHog telemetry off: `DISABLE_TELEMETRY=1` in every job or test that can launch it, and `DO_NOT_TRACK=1`. Runner egress is deny by default (Jim, 2026-12-21), designed in its own work. | Review | In force |
| E2E-009 | Skyvern's rustwright is the first-choice Rust browser driver, playwright-rs is used only where rustwright lacks a feature, and TypeScript Playwright only where both do (Jim, 2026-12-21). Rustwright is re-reviewed every 30 days to see what can leave playwright-rs; each review ends by writing the next one's dated to-do. | Dated to-do chain ([first review](../issues/rustwright-review-2027-01.md)) | In force |

### Rust tests of a screen

A screen test runs on the pretend device,
[`design_system_pretend_device`](../../design_system/pretend_device/README.md),
added as a dev-dependency: the app's components run in a `VirtualDom` with
no browser, the JavaScript they call is answered from a table, and the
test presses buttons and fills fields by their words and reads the screen
by role and name, the way a Playwright test uses `getByRole`. A screen
with no presses can also be rendered with `dioxus-ssr` alone. Blue Eel's
tests ([`test_device.rs`](../../sparkhill/blue_eel/src/test_device.rs))
show it on a whole app with a router. What needs a real browser stays a
browser test (E2E-001).

Render it and read it by role and name:

```rust
use design_system_pretend_device::{Screen, assert_has};

let screen = Screen::new(SignUp, (), &[]);
screen.assert_role("heading", "Sign up");
screen.assert_role("textbox", "Your name");
assert_has(&screen.html(), &["<h1>Sign up</h1>"]);
```

Press a button by its words (its text, `aria-label` or `name`):

```rust
let mut screen = Screen::new(Counter, (), &[]);
screen.click("Add one");
screen.assert_role("heading", "Count 1");
```

Fill a field, pick in a select and submit a form:

```rust
screen.type_in("name", "Ada");
screen.pick("team", "Lions");
screen.submit("Save");
screen.assert_role("status", "Saved Ada for Lions");
```

Saved state: the device answers each script from the table it was given,
and keeps every script the app runs, so a test can start from what was
saved and check what is saved next:

```rust
const SAVED: &str = "localStorage.getItem('name')";
let screen = Screen::new(SignUp, (), &[(SAVED.into(), "Ada".into())]);
screen.assert_role("paragraph", "Welcome back, Ada");
// ...after a submit:
assert!(screen.ran("localStorage.setItem('name', 'Ada')"));
```

These come from the crate's own tests
([`tests/screen.rs`](../../design_system/pretend_device/tests/screen.rs)).

### Playwright tests

Browser tests are Playwright tests in TypeScript, the one place besides
configuration where TypeScript is allowed ([typescript.md](typescript.md)).

- Spec files (`.spec.ts`) go in the app's `tests/` or `e2e/` folder,
  whichever its `playwright.config.ts` names as `testDir`.
- `mise run e2e` builds the app, and Playwright's `webServer` starts
  `mise run dev` itself; don't start a server first. `mise run test` and
  `mise run ci` run it after the Rust tests.
- Find things the way a user does: `getByRole`, `getByLabel`,
  `getByText`. Assert with `expect(...)`, which waits and retries.
- Tag a test with its requirement (`@req:<ID>`), and `@smoke` when it
  should also run, recorded, against the live site after a deploy
  ([evals.md](evals.md)).

```typescript
import { test, expect } from '@playwright/test';

test('the menu opens from the header', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Menu' }).click();
  await expect(page.getByRole('navigation', { name: 'Site' })).toBeVisible();
});
```

### Performance tests

How fast things are is tested too, in [performance.md](../../performance/docs/rules.md):
a flow with a time in its requirement gets a `@perf` Playwright test that
asserts that time (PERF-301), and a Cloudflare Worker gets `load` evals run
against a local `wrangler dev` (PERF-1xx). Page loads are Lighthouse CI's
job ([web.md](web.md)).

### Test personas

An app that declares personas (`authz/personas.toml`,
[auth_sdk decision 0007](../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md))
has at least one end-to-end test per persona that runs the app as it,
tagged `@persona:<key>` in its name or a comment (rule PER-006,
`chores personas`, in the audit). The tests sign in synthetic accounts
from a test token signer, never real ones:

- **The signer** is `auth_sdk_token_check`'s `test-identities` feature: a
  stand-in Auth0 tenant (`TestTenant`) that serves its JWKS on
  `127.0.0.1` and signs RS256 tokens for synthetic accounts (`test|<name>`,
  `<name>@test.invalid`, the `https://jimhillr.com/synthetic` claim). The
  Worker under `wrangler dev` gets `AUTH0_ISSUER` set to the tenant's
  issuer and runs its real token check. Add it under
  `[dev-dependencies]` only: the build fails with it on for wasm32 or in
  any optimized build, so no Worker, app bundle or release holds it.
- **Worker tests** (Rust) call `as_persona(&tenant, &app, "<key>")`: the
  persona's account asks for access, the synthetic admin (the Worker's
  `AUTHZ_RELATIONSHIPS` from `Account::admin_grant`) gives it the
  `tester` level, it turns the persona on through `/api/personas`, which
  loads its sample set, and `GET /v1/flags` must answer the persona as on.
  Send `PersonaSession::headers()` (the token and
  `x-jimhillr-synthetic: 1`) on every request after.
- **Playwright** uses the same steps through the `test-tenant` binary:
  serve the tenant as one of the config's `webServer`s
  (`test-tenant serve --dir <folder> --port <port>`), then
  `withPersonas(test, options)` from
  `auth_sdk/token_check/playwright/persona.ts` gives each test an
  `as_persona("<key>")` fixture that adds the token and the synthetic
  header to the page's requests to the app and its API only.

These tests run only against `wrangler dev` with local D1: the helper
refuses any URL but loopback `http://`, so they never reach anything
Cloudflare runs (PERF-201). No production eval runs as a persona, because it
would need a standing sign-in to the live apps
([evals decision 0002](../../evals/docs/decisions/0002-two-piles-of-evals.md),
item 6).

## Running Tests

### Using mise tasks

Every project has the same tasks (see [mise.md](mise.md)):

```bash
mise run test   # the project's tests (cargo test, plus npm test / Playwright for web apps)
mise run ci     # format check, clippy, build and tests: what CI runs
```

Always run `mise run ci` before completing a task to ensure all tests pass.

#### Code Coverage

Line coverage of every Rust project is measured each night (Jim,
2026-11-27) by `nightly-coverage.yml` with
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov), through
`standards/scripts/coverage.sh`. It runs the same tests as `mise run ci`
(`cargo test` with the features the `ci` task gives it, so a workspace's
default members), one job per top-level
Rust project; a project inside another Cargo workspace is counted in that
workspace.

| Rule | What it checks | Where | Status |
| --- | --- | --- | --- |
| COV-001 | A Rust project's line coverage is at least 85%. | `nightly-coverage.yml` | In force (Jim, 2026-12-09; raised from 80% to 85%, Jim, 2026-12-24): a project under 85% fails the run, except one listed in the shrinking baseline [`standards/coverage.toml`](../coverage.toml), which warns and fails only more than 0.5 points under its floor |
| COV-002 | A project's line coverage doesn't fall more than 0.5 points below its recorded best (a ratchet, [ci.md](ci.md#coverage-cov-002)). | Nightly coverage ratchet (issue) | Not yet |

Results go to the `coverage-results` data branch (never merged into
`main`): `projects/<project>.json` holds each project's latest number,
`history/<yyyy-mm>.jsonl` every run, and `summary.json` the total (covered
lines over all lines). The README's coverage badge is `badge.svg` on that
branch, and `badges/<project>.svg` is one per project for a project's own
README. Green is 85% or more, yellow 60% or more, red below. It is the
second data branch CI may push to, after `evals-results` (SEC-007).

Generated code counts too (Jim, 2026-12-09 and 2026-12-24). It is tested by
what it produces, not by unit tests of the generator, and holds only the
fields we use: [how infra does it](../../infra/README.md#how-the-generated-code-is-tested).

The baseline never gains a project, except in the change that raises the
minimum: it lists, once, each project that met the old minimum and misses
the new one, at its coverage that day, with an issue file. A project that
was already under the old minimum gets no floor and keeps failing the run.

Coverage isn't measured on PRs, so they stay fast. To see a project's
number locally:

```bash
cd <project>
bash ../standards/scripts/coverage.sh run   # writes target/coverage/coverage.json
cargo llvm-cov --open                       # the HTML report
```

`coverage.sh` uses `cargo-llvm-cov` from your PATH, or else downloads the
pinned release with mise. Coverage files (`lcov.info` and `coverage/`) are
excluded from git via `.gitignore`.

Cost: $0. The repo is public, so Actions minutes are free; the workflow
uses no Rust cache, so it doesn't eat the 10 GB Actions cache budget, and
its artifacts are a few hundred bytes kept for 3 days.

#### Fuzz testing

Parsers and evaluators of outside input are fuzzed weekly, and every
failure fuzzing finds becomes a named unit test in the ordinary suite (Jim,
2026-12-09). The FUZZ rules and how to write a target are in
[fuzzing.md](fuzzing.md) ([decision 0041](decisions/0041-fuzz-testing.md)).

### Manual Test Execution

For Rust projects:
```bash
cargo test
```

For TypeScript/Node.js projects:
```bash
npm test
```

For Playwright tests specifically:
```bash
npm test  # Runs all tests including Playwright
npx playwright test  # Runs only Playwright tests
```

## Test Organization

### Test File Locations

- **Rust unit tests**: In `#[cfg(test)]` modules within source files or in separate `tests/` modules
- **Rust integration tests**: In the `tests/` directory at project root
- **TypeScript unit tests**: Co-located with source files (`.test.ts`) or in `tests/` directory
- **Playwright tests**: In the app's `tests/` or `e2e/` directory (`.spec.ts` files)

### Test Naming Conventions

- Test functions should clearly describe what they test
- Use descriptive names like `test_returns_error_when_invalid_input` instead of `test1`
- Playwright test descriptions should read like user stories

## Test Coverage Goals

COV-001 above enforces the first goal in every Rust project;
the others are for review. Aim for:
- At least 85% code coverage for critical business logic
- 100% coverage for public APIs and error handling paths
- All edge cases and error conditions should be tested

## Continuous Integration

How fast CI must be (under 10 minutes, never over 30), which tests may be
picked instead of all run, and the full suite that passes before every
deploy are the CI rules in [ci.md](ci.md) ([decision 0040](decisions/0040-ci-speed-and-full-suite.md)).

All tests are automatically run in CI/CD pipelines:
- Tests must pass before a PR can be merged
- Failed tests will block the merge
- Fix all test failures before requesting review

## Best Practices

1. **Write tests first** when possible (Test-Driven Development)
2. **Keep tests simple** and focused on a single behavior
3. **Use descriptive assertions** that make failures easy to diagnose
4. **Avoid test interdependence** - each test should be able to run independently
5. **Clean up test data** after tests complete
6. **Mock external dependencies** to keep tests fast and reliable
7. **Test error cases** as thoroughly as success cases
8. **Update tests when requirements change** - don't just fix failing tests to pass

## Skipping Tests

While tests should not be skipped without good reason, when necessary:

- **Rust**: Use `#[ignore]` attribute with a comment explaining why
- **TypeScript**: Use `.skip()` with a comment explaining why

Both ignored/skipped tests should have associated tracking issues.
