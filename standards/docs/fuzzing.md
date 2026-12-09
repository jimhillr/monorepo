# Fuzz testing

Fuzzing feeds a function millions of generated inputs, steered toward code
no input has reached yet, and stops on the first panic, hang or broken
property. We fuzz on a schedule to find the edge cases our tests miss, and
every failure it finds becomes an ordinary unit test (Jim, 2026-12-09):

> "I think it would be very beneficial to do some random fuzz testing on
> some cadence to see if there are any edge cases our test suite does not
> cover. Any failure that fuzzing finds can become another real unit test
> ensuring that our unit tests are actually flexing the code and not just
> simply mocking everything and running lines without testing."

Why these tools and this cadence:
[decision 0041](decisions/0041-fuzz-testing.md). The work to get there is
the "Fuzz testing" epic in [standards/issues/](../issues/).
Coverage (COV rules) is in [testing.md](testing.md#code-coverage).

## Rules

| Rule | What it requires | Enforced by | Status |
| --- | --- | --- | --- |
| FUZZ-001 | Every Rust function that reads text or bytes from outside the program (a parser, a decoder, a request or file reader, a policy or schema evaluator) has a fuzz target, unless the project's `docs/fuzz.toml` says why not. | `chores fuzz --check` in the audit ([issue](../issues/fuzz-phase-3-targets-and-check.md)) | Not yet |
| FUZZ-002 | A fuzz target checks a property, not only "doesn't panic": a round trip (`parse(render(x)) == x`), agreement with a simpler reference, or an invariant on the output. A target with no property says why in a comment. | Review | In force for new targets |
| FUZZ-003 | Fuzz targets live in a `fuzz/` crate inside the project, with its own `[workspace]` and lockfile, so the nightly toolchain and fuzz dependencies never enter the project's own build, PR CI or Workers. | Review, `chores fuzz --check` | In force for new targets |
| FUZZ-004 | Every target runs on a schedule: each week, a fixed time box per target, from a workflow in the repo (never a hidden cron, [scheduled tasks](scheduled-tasks/README.md)). | `fuzz-weekly.yml` ([issue](../issues/fuzz-phase-1-weekly-run.md)) | Not yet |
| FUZZ-005 | Every failure fuzzing finds becomes, in the PR that fixes it, a named unit test in the project's ordinary suite (stable Rust, `cargo test`, no fuzz dependencies) that asserts the right behavior for the minimized input, not just that it no longer panics. The minimized input also goes into the target's committed corpus. | Review, the fix issue's checklist ([issue](../issues/fuzz-phase-2-findings-to-tests.md)) | In force |
| FUZZ-006 | A failure the scheduled run finds is a `fix` issue file in the project, worked before its new features, like a CI-102 failure. The run never fails PR CI or blocks a landing. | Weekly fuzz triage ([issue](../issues/fuzz-phase-2-findings-to-tests.md)) | Not yet |
| FUZZ-007 | Each project with targets shows a fuzz badge: targets, hours fuzzed in the last 30 days, and open findings (green with none open). | `fuzz-results` data branch ([issue](../issues/fuzz-phase-2-findings-to-tests.md)) | Not yet |

## How to write a target

Use [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) (libFuzzer) with
inputs typed through [`arbitrary`](https://docs.rs/arbitrary). From the
project folder, `cargo +nightly fuzz init` makes the `fuzz/` crate (FUZZ-003);
then one file per target in `fuzz/fuzz_targets/`:

```rust
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    // FUZZ-002: a property, not just "no panic".
    if let Some(expr) = spdx::parse(text) {
        assert_eq!(spdx::parse(&spdx::render(&expr)), Some(expr));
    }
});
```

A target calls the project's public library API, so a binary crate (such
as `chores`) first moves the code under test into a `lib.rs`.

Run it locally for a minute: `cargo +nightly fuzz run <target> --
-max_total_time=60`. A failure leaves the input in
`fuzz/artifacts/<target>/`; shrink it with `cargo +nightly fuzz tmin`.

## Turning a finding into a unit test (FUZZ-005)

1. Shrink the input (`cargo fuzz tmin`) and read it: what should the code
   have done?
2. Add a unit test next to the code, named for the behavior
   (`rejects_unclosed_parenthesis`, not `fuzz_crash_3`), with the input
   inline as a string or byte literal, asserting the right result.
3. Fix the code until the test passes on stable `cargo test`.
4. Copy the input into `fuzz/corpus/<target>/` so later runs start from it.

The unit test is what guards the bug from then on: it runs on every PR,
while the fuzzer runs weekly. That is the point of the rule: a test that
reproduces a real failure exercises the code, unlike a test that mocks the
code away to cover its lines.

## Property tests in the ordinary suite

A project may also write property tests with
[proptest](https://docs.rs/proptest), which run on stable inside `cargo
test` on every PR and keep failing cases in `proptest-regressions/`. They
complement fuzzing (random, not coverage-guided) and don't replace a fuzz
target for FUZZ-001.
