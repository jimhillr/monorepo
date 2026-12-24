# 0049: Prove risk-critical code with Kani, starting at 5% of its functions

- Status: Accepted (Jim chose Kani and the 5% start on 2026-12-16, and
  approved the rest on 2026-12-19 in
  [#1720](https://github.com/jimhillr/monorepo/pull/1720))
- Date: 2026-12-19
- Deciders: Jim
- Asked by: Jim, 2026-12-16 15:47 UTC: "We need to add standards around
  formal verification coverage on our repo. Lets start with 5% and set
  Kani as our tool for doing formal verification. Start with risk critical
  libraries and flows."
- Standard: [formal-verification.md](../formal-verification.md) (FV rules)
- Related: [decision 0041](0041-fuzz-testing.md) (fuzzing),
  [decision 0042](0042-power-of-ten.md) (Power of 10, P10-5 assertions),
  [decision 0015](0015-code-quality-process.md) (ratchet),
  [decision 0040](0040-ci-speed-and-full-suite.md) (CI speed),
  [user trust](../user-trust.md)

## Context

Tests and fuzzing sample inputs. For the code that decides who someone is,
what they may do and what they pay, a missed input is a harm to a user, not
just a bug, so Jim asked for proofs over a share of that code, with Kani as
the tool and 5% as the start.

[Kani](https://github.com/model-checking/kani) (MIT OR Apache-2.0, from
AWS, used on the Rust standard library verification effort) compiles a
harness and the code it calls to CBMC, a bounded model checker, and checks
every value of the harness's symbolic inputs up to the stated bounds. It
needs no annotations in the code under proof and runs as `cargo kani`.

We tried it on 2026-12-19 in a cloud sandbox (Kani 0.68.0, 4 cores, 15 GB):

- `cargo install --locked kani-verifier` took about 3 minutes and
  `cargo kani setup` (its own nightly and CBMC) about 4 more.
- **Passed in seconds:** `auth_sdk_authz`'s `is_name` and `is_object_id`
  (accepted names and IDs never hold a relationship separator; 14 s each),
  `pay_core`'s `AppId::new` (accepted ids are clean slugs; 22 s) and
  `CheckoutRequest::new` (an accepted request is inside its limits with
  https return URLs, for every amount and every pair of limits; 4 s).
- **Too slow as written:** `AppId::new` with `str::contains("--")` ran past
  4 minutes even at 4 bytes (Kani unrolls the SIMD substring search); the
  byte-level `windows(2)` form of the same check verified in 22 s.
  `CheckoutRequest::new` formatted both amounts into its error on the way
  out and timed out; with typed errors formatted only on display it took
  4 s. The attribution reference round trip (`format!`, `split_once`,
  `str::trim`) ran out of memory even split in two.
- **The proofs bite:** letting `is_object_id` accept `:` made Kani fail with
  a counterexample at once.

Other tools we considered: Prusti and Creusot (deductive, need
specifications written in the code and a separate toolchain, more effort
per function), Verus (verified Rust dialect, would fork our code), and
proptest or fuzzing alone (samples, not proofs; they stay).

## Decision

1. **Kani is the formal verification tool.** Harnesses live in the crate,
   in `src/verification.rs` behind `#[cfg(kani)]`, so they reach private
   functions and never enter a build, a Worker or `cargo test` (FV-004).
   Kani brings its own pinned nightly; our projects stay on stable. Kani is
   a tool we run, like cargo-fuzz, not a dependency we link or ship, so it
   adds nothing to `licenses.toml`.
2. **Risk-critical code is listed per project** in `docs/verification.toml`
   (FV-001): crates that decide identity, access, money, secrets or tenant
   data. The first list is `auth_sdk` (`authz`, `token_check`), `pay`
   (`core`, `gate`, `stripe`), `sponsor`, `secrets` (`broker`) and
   `product_db`.
3. **Coverage is the share of non-test functions named on a passing
   harness's `Proves:` line**, per listed crate, at least 5% to start
   (FV-002). Functions, not lines, because Kani's line coverage is still
   unstable and a function count is cheap, deterministic and readable in a
   PR. The floor only goes up: when a crate's share passes its floor by a
   whole point, `chores verify --update` raises it, as the quality
   ratchet does.
4. **Flows, not just validators** (FV-003). Each risk-critical flow gets a
   proof of the decision itself: the access check, the token check, the
   checkout limits, sealing, and tenant scoping in `product_db`.
5. **Every harness stays cheap** (FV-005): under 2 minutes and 4 GB. Code
   in a risk-critical crate may be reshaped to be checkable (byte-level
   checks, typed errors) when the behavior is unchanged and unit tests show
   it.
6. **Proofs run on PRs and weekly** (FV-006), through one `chores verify
   run` command so either forge's CI can call it: on a PR, the harnesses
   of changed projects, in their own job, with Kani cached; weekly, all
   of them. A failing proof fails the PR like a failing test.
7. **A counterexample becomes a unit test** (FV-007), as fuzzing findings
   do.

Starting state, counted by hand on 2026-12-19 (`chores verify` will count
it from phase 1):

| Crate | Functions (non-test) | Proven | Share |
| --- | --- | --- | --- |
| `pay/core` | 36 | 2 | 5.6% |
| `auth_sdk/authz` | 343 | 2 | 0.6% |
| `auth_sdk/token_check` | 70 | 0 | 0% |
| `pay/gate`, `pay/stripe` | 37 | 0 | 0% |
| `sponsor` | 39 | 0 | 0% |
| `secrets/service` | 84 | 0 | 0% |
| `product_db` | 74 | 0 | 0% |
| All | 683 | 4 | 0.6% |

## Downsides

- **Bounded, not total.** A proof holds up to its bounds (often 4 to 6
  bytes of symbolic string). Limits beyond them stay unit tests, and a bug
  that needs a long input can hide past the bound.
- **String-heavy code is hard for Kani.** Substring search, Unicode
  trimming and `format!` blow up; parsers like `Schema::parse` may need
  stubbing (unstable in Kani) or careful splitting. Some reshaping of
  risk-critical code is the price, kept small by FV-005.
- **A share of functions is a blunt measure.** A trivial getter counts the
  same as the access check. FV-003 is what keeps proofs on what matters;
  review should refuse harnesses that only pad the count.
- **Install cost and a nightly.** About 7 minutes uncached and a pinned
  nightly that Kani upgrades on its own schedule; we pin the Kani version
  and bump it by PR.

## Cost at scale

PR runs prove only the changed project's harnesses (about 20 seconds each
today), plus about 1 minute to restore Kani from the CI cache. The weekly
run proves everything.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (7 crates, about 35 harnesses at 5%) | $0 while the repo is public. Private on GitHub Free: about 15 minutes a week weekly plus about 2 minutes on each PR that touches a listed crate, roughly 150 of the 2,000 included minutes, $0 | GitHub Free private: 2,000 Actions minutes a month (about 8%); GitLab Free 400, so GitLab runs only on PRs it gates | Phase 1 (measure and run): 1 thread. Reaching 5%: about 1 thread per project, 5 to 7 threads |
| 5x (about 35 crates, 175 harnesses) | $0: weekly run about 1 hour, about 600 minutes a month with PRs | GitHub's 2,000 (about 30%) | About one proof thread a week to keep floors rising |
| 100x (about 700 crates, 3,500 harnesses) | $0 on the self-hosted runner of forge decision 0009; on hosted runners the weekly run would be about 20 hours, so it proves the least recently proven harnesses first within a 2-hour cap, and full runs move to our own runner. About $16 a month if left on hosted runners at $0.008 a minute | GitHub's 2,000 minutes if still on hosted runners | A standing verification actor raising floors |

No new vendor: Kani and CBMC are open source tools run on runners we
already use.
