# 0041: Fuzz on a weekly schedule, and turn every finding into a unit test

- Status: Accepted (Jim, 2026-12-09 07:21 UTC, including NCSA for fuzz crates only)
- Date: 2026-12-09
- Deciders: Jim
- Asked by: Jim, 2026-12-09 07:02 UTC: "We should also add a fuzz testing
  requirement to our quality domain. I think it would be very beneficial to
  do some random fuzz testing on some cadence to see if there are any edge
  cases our test suite does not cover. Any failure that fuzzing finds can
  become another real unit test ensuring that our unit tests are actually
  flexing the code and not just simply mocking everything and running lines
  without testing."
- Standard: [fuzzing.md](../fuzzing.md) (FUZZ rules)
- Related: [cargo-anvil compared](../research/2026-12-cargo-anvil-compared.md)
  (left fuzzing for later), [testing.md](../testing.md#code-coverage)
  (COV-001), [decision 0015](0015-code-quality-process.md) (quality
  process), [decision 0040](0040-ci-speed-and-full-suite.md) (CI speed),
  [forge decision 0009](../../../forge/docs/decisions/0009-private-github.md)
  (CI off forge runners)

## Context

COV-001 counts the lines our tests run, not whether the tests would notice
those lines doing the wrong thing. A test that mocks the code away still
counts. Fuzzing attacks the gap from the other side: it generates inputs
until one breaks the code, so what it finds is an edge case no test covered.

The [Anvil comparison](../research/2026-12-cargo-anvil-compared.md) put
fuzzing off because it mainly finds undefined behavior in `unsafe` code,
which we forbid. That undersold it for us: most of our risky code is
parsers and evaluators of outside text (schema and policy files in
`auth_sdk/authz`, sealed grants, issue and plan front matter in `chores`,
SPDX expressions, HTTP headers), where a panic is a denial of service and a
wrong answer can be a wrong access decision.

We tried the tools on 2026-12-09:

- **cargo-fuzz (libFuzzer).** A scratch target over
  `auth_sdk_authz::Schema::parse`, `GrantPath::parse` and `check_sealed`
  built in 13 seconds and ran 4.5 million inputs in 2 minutes on one core,
  no failure. Needs a nightly toolchain. Its `libfuzzer-sys` crate is
  `(MIT OR Apache-2.0) AND NCSA`, and NCSA is not on our
  [license list](../../licenses.toml) yet.
- **Bolero.** Anvil's choice: one harness runs as a random property test
  under stable `cargo test` and as a coverage-guided fuzzer on nightly.
  Blocked today: `bolero-generator-derive` 0.13.5 pins `indexmap = "=2.11.2"`,
  which no project using `toml` 1.2 can resolve (`chores` failed to add it).
- **proptest.** Stable and inside `cargo test`, keeps failing cases in a
  file, but random rather than coverage-guided: good for properties, weak
  at finding deep parser edges.

## Decision

1. **cargo-fuzz with libFuzzer is the fuzzer.** Targets live in a `fuzz/`
   crate inside each project with its own `[workspace]` and lockfile, and a
   dated nightly pinned in `fuzz/rust-toolchain.toml`, so nightly and fuzz
   dependencies never touch the project's stable build, PR CI or Workers
   (FUZZ-003). proptest stays allowed for property tests in the ordinary
   suite. Bolero is the planned end state (Jim, 2026-12-09: "Let's plan
   to switch to bolero at some point. check back in 90 days"): one
   harness that stable `cargo test` replays on every PR. Phase 4 re-checks
   its `indexmap` pin on 2027-03-09 and switches once it is gone.
2. **Allow NCSA, for fuzz crates only.** libFuzzer is linked into the fuzz
   binary, which we never ship. NCSA is a permissive BSD-style license that
   asks for the notice. Adding a license is Jim's call (licenses.md); this
   record asks for it, and phase 1 adds it to `licenses.toml` once approved.
3. **Weekly, with a fixed budget.** `fuzz-weekly.yml` runs Sunday, each
   target time-boxed (10 minutes to start), each job under 30 minutes
   (CI-103), the total capped at 60 fuzzing minutes a week. When targets
   outgrow the cap, the run takes the least recently fuzzed first, so cost
   stays flat as projects grow. The work is one `chores fuzz run` command,
   so a GitLab scheduled pipeline can call the same thing; its schedule
   stays off until CI moves off forge runners (forge decision 0009), since
   GitLab Free has 400 minutes a month. The schedule is in the repo, so it
   is not a hidden cron.
4. **Every finding becomes a unit test (FUZZ-005).** A failure is a `fix`
   issue file (FUZZ-006). The fix PR adds a named unit test with the
   minimized input inline that asserts the right behavior, on stable
   `cargo test`, and adds the input to the committed corpus. The unit test
   guards the bug on every PR; the fuzzer keeps looking weekly.
5. **Targets check properties (FUZZ-002)**, such as round trips, not only
   "no panic", so a passing target means the code did the right thing.
6. **A badge per project (FUZZ-007)** from a `fuzz-results` data branch,
   a data branch like `evals-results` and `coverage-results`
   (SEC-007 updated in phase 2): targets, hours fuzzed in 30 days, open
   findings.
7. **Targets first, in this order:** `auth_sdk/authz` (schema, grant path,
   sealed grants, then Cedar policy evaluation once
   [auth_sdk decision 0003](../../../auth_sdk/docs/decisions/0003-cedar-spike.md)
   lands code), then `chores` parsers (issues, plans, scheduled-task docs,
   SPDX, HTTP headers, quality baseline), which first need a `lib.rs`.
   After that FUZZ-001 is checked by the audit over every project, with
   exemptions in each project's `docs/fuzz.toml`.

Mutation testing (`cargo-mutants`) answers Jim's question most directly,
"would a test notice if this line were wrong?", and is the follow-up the
Anvil comparison named. It is a separate issue, not part of this record.

## Downsides

- Nightly can break the fuzz build. Only the weekly run uses it, on a
  dated pin bumped monthly, so PR CI is never affected.
- A week's fuzzing finds less than continuous fuzzing (OSS-Fuzz style).
  We take that for the cost; a target can be run longer by hand.
- Fuzz crates add lockfiles to keep current and license-check.
- Findings create fix work that jumps the queue (FUZZ-006). That is the
  intent, but a noisy target could crowd out features; a target that keeps
  failing on the same root cause is fixed or narrowed, not ignored.

## Cost at scale

Builds are about a minute per fuzz crate; fuzzing is capped at 60 minutes a
week whatever the number of targets, so about 300 runner minutes a month.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 6 targets in 2 projects) | $0 while the repo is public. Private on GitHub Free: about 300 of the 2,000 included minutes, $0 | GitHub Free private: 2,000 Actions minutes a month (15% of it); GitLab Free 400, so the GitLab schedule stays off | Phases 1 to 3: about 3 threads; each finding about one short thread |
| 5x (about 30 targets) | $0: the cap holds runner time at about 300 minutes; each target fuzzed every few weeks | Same 15% of GitHub's 2,000 | About one finding thread a week at first, falling as targets mature |
| 100x (about 600 targets) | $0 on the self-hosted runner of forge decision 0009; on GitHub-hosted runners, raising the cap to keep each target fuzzed monthly would be about 3,000 minutes, about $8 a month at $0.008 a minute | GitHub's 2,000 minutes if still on hosted runners | Findings triage becomes a standing weekly thread |

No new vendor: cargo-fuzz, libFuzzer and proptest are open source tools
run on runners we already use.
