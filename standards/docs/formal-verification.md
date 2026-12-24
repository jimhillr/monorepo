# Formal verification

A test checks the inputs someone thought of; a fuzzer checks the inputs it
happens to generate. A proof checks every input. We prove the properties
that would hurt the people who use our apps if they were wrong (who someone
is, what they may do, what they pay, what is sealed), with
[Kani](https://model-checking.github.io/kani/), and we hold a minimum share
of that code under proof (Jim, 2026-12-16):

> "We need to add standards around formal verification coverage on our
> repo. Lets start with 5% and set Kani as our tool for doing formal
> verification. Start with risk critical libraries and flows."

Why Kani, why 5% and how it runs: [decision 0049](decisions/0049-formal-verification-with-kani.md).
The work to get there is the "Formal verification" epic in
[standards/issues/](../issues/) and the `formal-verification-*` issue files
in each risk-critical project. Fuzzing ([fuzzing.md](fuzzing.md)) and
coverage ([testing.md](testing.md)) stay; this sits beside them.

## What Kani proves, and what it doesn't

Kani is a bounded model checker for Rust: a harness says "for any input
like this, this holds", and Kani checks every value of that input, up to the
loop and length bounds the harness states. Within the bound the answer is a
proof, not a sample; outside it, it says nothing. So every harness states
its bound, and a limit beyond it (such as a 1024-byte ID cap) stays a unit
test. Kani also proves for free, on every path it explores, that nothing
panics, overflows or indexes out of bounds.

## Risk-critical code

Code is risk-critical when a wrong answer harms an end user
([risk](glossary.md)): it decides who someone is (sign-in, tokens), what
they may do (access checks, grants, levels), moves or counts their money
(checkout, receipts, the sponsorship portal), seals or hands out secrets,
or keeps one product's or one person's data apart from another's. A
**risk-critical flow** is one such decision end to end, such as "this
token is a signed-in user", "this person may do this", "this checkout is
inside the limits" or "this row belongs to this tenant".

Each project that has some lists its crates in its own
`docs/verification.toml` (never in a shared list, per
[decision 0022](decisions/0022-project-metadata-and-product-docs.md)):

```toml
[[crate]]
path = "authz"
why = "Decides what each person may do (the access check) and seals grants."
floor = 5
```

## Rules

| Rule | What it requires | Enforced by | Status |
| --- | --- | --- | --- |
| FV-001 | Every project with risk-critical code lists those crates in `docs/verification.toml`, each with why it is risk-critical. A new crate that decides identity, access, money, secrets or tenant data is listed in the PR that adds it. | Review now; `chores verify --check` in the audit ([issue](../issues/formal-verification-1-measure-and-run.md)) | In force by review |
| FV-002 | **Coverage.** At least 5% of the non-test functions in each listed crate are named on a harness's `Proves:` line, and the harness passes. A crate's `floor` only goes up, like the quality ratchet (QUAL-501); 5% is the starting floor for every crate. | `chores verify --check` ([issue](../issues/formal-verification-1-measure-and-run.md)) | Not yet |
| FV-003 | **Flows.** Every risk-critical flow has at least one harness proving its decision property (the access check never grants without a relationship, a checkout never leaves its limits, a token check never accepts an expired or wrongly signed token), not only its input validation. | Review; the project's `formal-verification-*` issue | Not yet |
| FV-004 | **Shape.** Harnesses live in the crate, in `src/verification.rs` behind `#[cfg(kani)] mod verification;`, so they reach private functions and never enter a build, a Worker or PR CI's `cargo test`. The crate allows the `kani` cfg (`unexpected_cfgs = { level = "warn", check-cfg = ["cfg(kani)"] }` under `[lints.rust]`). Each harness has a `/// Proves: \`fn\`` line naming what it covers, says its property and its bound in its doc comment, and asserts a property, not only "doesn't panic". | Review, `chores verify --check` | In force for new harnesses |
| FV-005 | **Cost.** Each harness finishes in under 2 minutes and 4 GB of memory on a CI runner. One that doesn't is narrowed (smaller bound, concrete values for the parts not under proof) or the code is made checkable (see below), never left slow. | `chores verify run` stops a harness at 2 minutes; memory by review | In force |
| FV-006 | **Runs.** Proofs run on every PR that changes a project with harnesses, and every harness weekly, from the repo (never a hidden cron). A failing proof fails the PR like a failing test. Kani's version is pinned. | `chores verify run` in [Weekly verification](../../.github/workflows/weekly-verification.yml), with a light on pane's repo health; on every PR that changes a listed crate, not yet ([issue](../issues/formal-verification-1-prove-on-pull-requests.md)) | In force weekly and on PRs that change a proof |
| FV-007 | **Findings.** A counterexample Kani finds becomes, in the PR that fixes it, a named unit test with the failing input inline that asserts the right behavior, as FUZZ-005 asks for fuzzing. | Review | In force |

## How to write a harness

Install once: `chores verify setup`, the version CI proves with (it brings its own pinned nightly; the project's build stays on stable).
Then add `src/verification.rs`:

```rust
//! Kani proofs (standards/docs/formal-verification.md).

use crate::object::is_object_id;

/// Any ASCII string of at most `N` bytes.
fn any_ascii<const N: usize>(buf: &mut [u8; N]) -> &str {
    *buf = kani::any();
    let len: usize = kani::any_where(|len| *len <= N);
    kani::assume(buf[..len].is_ascii());
    match core::str::from_utf8(&buf[..len]) {
        Ok(text) => text,
        Err(_) => unreachable!("ASCII is always UTF-8"),
    }
}

/// Proves: `is_object_id`
///
/// An accepted ID never holds a relationship separator. Bound: 5 bytes.
#[kani::proof]
#[kani::unwind(7)]
fn object_ids_hold_no_separator() {
    let mut buf = [0u8; 5];
    let text = any_ascii(&mut buf);
    if is_object_id(text) {
        assert!(text.bytes().all(|b| !matches!(b, b':' | b'#' | b'@')));
    }
}
```

Run `cargo kani` in the crate (`cargo kani -p <crate>` in a workspace), or
`cargo kani --harness <name>` for one; `chores verify run` proves every
harness in the repo, as CI does. Before trusting a new harness,
break the code on purpose and check that Kani fails: a proof that can't
fail proves nothing.

## Making code checkable

What we learned writing the first harnesses (2026-12-19):

- **Keep symbolic strings short.** 4 to 6 bytes is usually enough to reach
  every branch of a validator; longer limits are unit tests.
- **Prefer byte-level checks in risk-critical validators.** `str::contains`
  with a string pattern, `str::trim` and `format!` pull in SIMD search,
  Unicode tables and the formatting machinery, which ran for minutes or
  out of memory. `bytes.windows(2).any(|w| w == b"--")` says the same
  thing and verifies in seconds.
- **Build error messages when they are shown, not when they are made.** An
  error holding typed values (`TooSmall(Money, Money)`) and formatting
  them in its `Display` keeps formatting out of the proof.
- **Use concrete values for what the proof isn't about.** The checkout
  proof picks its URLs from a few fixed strings and keeps every amount and
  limit symbolic.
- **Split a proof that runs out of memory** into one per part, or leave it
  as an issue that names the blocker (Kani's stubbing is still unstable).
