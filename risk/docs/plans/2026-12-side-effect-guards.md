# Plan: catch side effects our code shouldn't have

- Asked by: Jim, 2026-12-16: "I'd like to explore tooling to ensure we
  don't have undesired side-effects ever leaking from our code. This
  would help us find injected exploits missed during code review."
- Domain: risk. Owner: `risk-reviewer` (Jim).
- Kind: tooling, in the dev plane, plus one small library for Workers.
  No new vendor, no service, no money.
- Status: proposed. This page is research and a recommendation; nothing
  is adopted until Jim says yes. Each phase is an issue file in
  [risk/issues/](../../issues/) (epic "Side-effect guards").
- Related: formal verification with Kani is a separate piece of work
  (Jim's same message). Kani proves what a function computes; this plan
  is about what code *does to the world* (network, files, processes,
  secrets), which Kani doesn't look at.

## Goal

Make every side effect in our Rust code **declared, visible in review,
and checked by a machine**, so that a change which quietly adds one (a
call home, a file write, a spawned process, a read of a secret) fails
CI or is labeled `needs-human`, whether it came in through:

1. **our own code**, in a PR a reviewer (person or agent) approved
   without spotting it;
2. **a dependency update**, where nobody reads the crate's code; or
3. **build-time code**, a dependency's `build.rs` or proc macro, which
   runs on the CI runner with whatever that runner can reach.

The check can't prove there is no exploit. It turns "someone would have
to notice" into "a machine notices a new effect and a person approves
it", which is the gap review leaves.

## What a side effect is here

| Effect | Where it matters most | Today |
| --- | --- | --- |
| Outbound network (`net`, Worker `fetch`) | Workers holding tokens or personal data; CLIs in CI | Not checked. 9 crates call `worker::Fetch` (forge merger, reviewer and gate, secret management, pane, sponsor, bear_down live, auth_sdk token_check and edge_flags) |
| Filesystem (`fs`) | CLIs and build scripts in CI | Not checked (412 `std::fs::` uses, nearly all in `chores` and admin CLIs) |
| Processes (`process`) | CLIs and build scripts in CI | Not checked (52 `std::process::Command` uses) |
| Environment and secrets (`env`) | Anything that runs while a token is in the environment | Not checked (49 `std::env::var` uses) |
| JavaScript interop in wasm (`wasm_bindgen` imports, `js_sys::Reflect`, `js_sys::Function`) | Workers and browser apps: a way to reach `fetch` without naming it | Not checked |
| Memory unsafety, FFI | Everywhere | Checked: `unsafe_code = "forbid"` (LIN-002) in our code |
| Build-time code (`build.rs`, proc macros) | Every CI job, including deploys | Not contained |

Workers already limit a lot: a Worker has no filesystem or processes,
and reaches storage only through bindings that `wrangler.toml` and the
risk model (`docs/threat.toml`) declare and IaC reviews. Its one open
door is outbound `fetch` to any host. Browser apps have the CSP
(security rule 3), whose `connect-src` is the same allowlist for the
browser. CLIs and build scripts in CI have no limits at all.

### A finding while looking: deploys build with the token in the environment

`standards/tasks/cloudflare-worker.toml` runs `wrangler deploy` without
`--no-build`, and each Worker's `wrangler.toml` has
`[build] command = "worker-build --release"`. So in Push Main CI/CD, the
release build of every dependency's `build.rs` and proc macros runs in
the deploy step, where `CLOUDFLARE_API_TOKEN` is set
(`.github/workflows/mise-projects.yml`, the `mise run deploy` step). A
compromised build script in any of a Worker's dependencies could read
that token. The earlier `mise run ci` step in the same job also runs
build scripts that could leave something behind for the deploy step to
run. Phase 3 fixes this whatever else Jim decides; it is the cheapest,
highest-value change in this plan.

Done on 2026-12-19: deploy tasks build nothing; `mise run release` builds
the bundles and binaries first, in a step with no secrets. wrangler 4 has
no `--no-build` flag and always runs `[build]`, so a Worker deploys from
`.wrangler.deploy.toml`, a copy of wrangler.toml without it. SEC-008 and
SEC-009 (`chores secret-builds`,
[security.md](../../../standards/docs/security.md#checks)) keep it so. Since 2026-12-26 the infra workflows build `infra` before any
step holds a secret to act with, and the Android APK is signed after it is
built. Left: the weekly drift job, which goes with
[its move to the job engine](../../../operate/issues/jobs-infra-drift.md),
and [the deploy in its own job](../../issues/side-effects-deploy-own-job.md),
so a build step can't leave something behind for it.

## Tools we looked at

Versions and dates from crates.io on 2026-12-19.

| Tool | What it catches | Covers | State | Verdict |
| --- | --- | --- | --- | --- |
| [Clippy `disallowed_methods` / `disallowed_types`](https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_methods) | Any call to a listed function or type in **our own** crates, on any target, wasm included | Way 1 | Already in our toolchain | **Adopt** |
| [Cackle (`cargo-acl`)](https://github.com/cackle-rs/cackle) 0.9.0, May 2026 | Which API classes (`net`, `fs`, `process`, `env`, ...) **each crate in the tree** reaches, from the linked code (dead code ignored); a crate gaining a class it isn't allowed fails. Can also run `build.rs`, proc macros and tests in a bubblewrap sandbox | Ways 1, 2, 3 | Linux only, native targets only (not wasm32); one maintainer; about 19,000 downloads | **Adopt** for CLIs and libraries; Workers by their native build |
| [cargo-vet](https://github.com/mozilla/cargo-vet) 0.10.5, Dec 2026 | Requires a recorded audit for every crate version we ship, and imports audits from Mozilla, Google, the Bytecode Alliance and others | Way 2 | Mature, used by Firefox and Chromium; about 840,000 downloads | **Trial**, after Cackle: it needs review effort per update |
| [cargo-scan](https://github.com/plsyssec/cargo-scan) 0.3.0, Oct 2026 | Static effect analysis per function across crates, with reusable audit files; UC San Diego research ([paper](https://arxiv.org/abs/2602.06466)) | Way 2 | Research tool; interfaces unstable | **Assess**: re-check mid-2027 |
| [cargo-capslock](https://fosdem.org/2026/schedule/event/QGCFDA-using_capslock_analysis_to_develop_seccomp_filters_for_rust_and_other_services/) (Rust Foundation, funded by Alpha-Omega) | Capability report from LLVM bitcode, the Rust port of Google's Capslock; aims at seccomp profiles | Way 2 | Experimental, not on crates.io | **Assess**: our services are Workers, where seccomp doesn't apply |
| [CodeQL for Rust](https://codeql.github.com/) | Taint paths (user input to a sink) in our code | Way 1 | Already runs weekly ([decision 0008](../../../standards/docs/decisions/0008-codeql-rust-weekly.md)) | Keep. Custom queries for "secret reaches `fetch`" are an **Assess** |
| [cargo-geiger](https://github.com/geiger-rs/cargo-geiger) 0.14.0 | Counts `unsafe` per crate | Way 2 | Mature | **Hold**: `unsafe` is one effect of many, and Cackle reports it per crate too |
| [cargo-crev](https://github.com/crev-dev/cargo-crev) 0.27.1 | Web-of-trust code reviews | Way 2 | Small reviewer community | **Hold**: cargo-vet's imported audits cover more of our tree |
| [`cap-std`](https://github.com/bytecodealliance/cap-std), Landlock | Capability-style filesystem and sandboxing inside our own CLIs | Way 1 at runtime | Mature, Linux-only for Landlock | **Assess** for CLIs that hold tokens, after phase 4 |
| CI egress firewalls (for example StepSecurity harden-runner) | Blocks unexpected network calls from a CI job | Ways 2, 3 | GitHub Actions only | **Hold**: adds a GitHub dependency beyond the forge ("GitHub is only a forge") |

## What we tried

Both spikes ran in a cloud sandbox on 2026-12-19, with 4 cores.

1. **Cackle on `risk/`** (85 crates). `cargo acl --no-ui
   --auto-accept-fixes` wrote a 204-line `cackle.toml` from scratch in
   1 minute 31 seconds (cold build): 46 of the 85 crates need no
   permissions; `risk_model` may use `process`, `risk_cli` `env`, `fs` and
   `process`; build scripts and proc macros get their own lists. Then we
   added one line to `risk_model`, `std::net::TcpStream::connect(...)`,
   inside a function the CLI calls, and re-ran without auto-accept. It
   failed: `ERROR: 'risk_model' uses disallowed API 'net'`, naming the
   file, line and function. That is the injected-exploit case this plan
   is for.
2. **Clippy on `auth_sdk/token_check` for `wasm32-unknown-unknown`.** A
   `clippy.toml` listing `worker::Fetch::send`, `std::process::Command::new`
   and `std::net::TcpStream::connect` reported the one real call,
   `src/webcrypto.rs:34` (fetching Auth0's keys), as
   ``use of a disallowed method `worker::Fetch::send` ``. Cackle can't do
   this part: it reads native object files, and the crate's Worker code
   only builds for wasm.

## Recommendation

Four layers, cheapest first. Layers 1 to 3 are free tools we can run in
the hooks and PR CI today; layer 4 is a small library.

### Layer 1: our own code declares its effects (Clippy)

- One shared list of effectful APIs, `standards/effects/clippy.toml`
  (network, filesystem, processes, environment, and the wasm escape
  hatches: `worker::Fetch`, `worker::Request::new_with_init`,
  `web_sys::Window::fetch_with_*`, `js_sys::Reflect::get`,
  `js_sys::Function::new_*`, `js_sys::eval`), copied into each project's
  `clippy.toml` by a `chores` command so it doesn't drift.
- `disallowed_methods` and `disallowed_types` are errors in CI. Each
  real effect gets `#[expect(clippy::disallowed_methods, reason = "...")]`
  on the one function that does it, which makes every effect site a
  greppable line with a reason.
- `chores effects --base origin/main` lists the effect sites a PR adds
  or removes. The **Security summary** job puts that list in the job
  summary and labels the PR `needs-human` when it adds one, the same way
  it handles a PR that weakens security today. An attacker can add the
  `expect` line too, but then it is a labeled, listed change that a
  person approves, not a line lost in a big diff.
- `#[wasm_bindgen] extern` blocks (new JavaScript imports) in our crates
  count as an effect site too, since they can reach any browser or
  Worker API.

Started on 2026-12-19: the list, `chores effects` (the SEC-010 and
SEC-011 audit checks, `--sync`, and `--base` in the Security summary) and
security rule 10. "Warnings first" is per project: the 9 projects that
carry the list now (`secrets/service`, `forge/gate`, `forge/reviewer`,
`sponsor`, `bear_down/live`, `auth_sdk/token_check`,
`auth_sdk/edge_flags`, `auth_sdk/authz`, `product_db`) fail clippy on an
undeclared effect, and the other 42 are in
`standards/effects/baseline.toml`, where `--base` only warns about lines
that name an effectful API. Left:
[the other projects](../../issues/side-effects-declare-everywhere.md) and
[chores](../../issues/side-effects-declare-chores.md). Clippy only sees
calls by name, so the list grows as we find escape hatches (for example
`js_sys::Function::apply` on a function found some other way than
`Reflect::get`).

### Layer 2: each dependency may use only what it used before (Cackle)

- A committed `cackle.toml` beside each `Cargo.lock` (51 today), started
  with `--auto-accept-fixes` and reviewed once.
- PR CI and the hooks run `cargo acl --no-ui` for the lockfiles a change
  touches; nightly runs it for all of them. A dependency update that
  gives a crate a new API class (a parser that starts using `net`) fails,
  and allowing it is a `cackle.toml` change, which the security summary
  treats as a security file (`needs-human`).
- Workers: run it on the crate's native build (tests and libraries),
  which covers the dependencies they share with wasm. The wasm-only glue
  is layer 1's and layer 4's job.

### Layer 3: build-time code can't reach secrets (deploy split, sandbox)

- Deploys build nothing with a token set: `mise run release` builds the
  Worker or site in a step with no secrets, and `mise run deploy` runs
  `wrangler deploy --no-build` (Pages already deploys a built folder).
  The same for any job that holds a secret and builds Rust.
- Cackle's bubblewrap sandbox runs each `build.rs` and proc macro with
  no network and a read-only view of the source, wherever Cackle runs.
  Build scripts that really need more (none known today) get it in
  their `cackle.toml` entry.

### Layer 4: Workers fail closed on undeclared hosts (runtime)

- A small shared-plane library, `risk/egress` (or a module of an existing
  Worker crate if one fits better), wraps outbound fetch: the hosts a
  Worker may call are compiled in from its risk model (a new
  `[[egress]]` table in `docs/threat.toml`), a call to any other host
  is refused and counted in telemetry, with no URL or body logged.
- Layer 1 makes this wrapper the only allowed caller of
  `worker::Fetch::send`, so the static and runtime checks back each other
  up: static catches a new call site, runtime catches a known call site
  sent somewhere new (a URL built from input, or swapped in a later PR).
- The risk check gets a drift rule: each `[[egress]]` host has a
  matching surface or vendor entry, and a host added is `needs-human`.

### Later: audited dependencies (cargo-vet)

Once layers 1 to 3 run, trial cargo-vet on the two projects that hold
the most power, `secrets/service` and `forge` (the gate, merger and
reviewer). Import the public audit sets, record our 1,254 unique crates
as exemptions, and let the exemptions list only shrink (the same
ratchet as the quality and post-quantum checks). New or updated crates
need an audit, which a risk actor run can draft from `cargo vet diff`
for a person to sign. Widen it only if the effort per update stays
small.

## Phases

| Phase | What | Needs | Money |
| --- | --- | --- | --- |
| 0 | Jim reviews this plan; the rule ("every side effect is declared and checked") lands in `security.md` as rule 10 | Jim | $0 |
| 1 | Layer 1: the shared Clippy list, `chores effects`, `expect` lines on today's effect sites, the security summary label; warnings first, then errors | A code PR, then one per project with many sites (`chores`) | $0 |
| 2 | Layer 2: Cackle pinned in `mise.toml`, `cackle.toml` per lockfile, PR CI and nightly runs, as warnings for two weeks, then errors | A code PR | $0 |
| 3 | Layer 3: deploy builds with no token (`--no-build`); Cackle's sandbox on in CI (bubblewrap on the runner) | A code PR in `standards/tasks` and the workflows | $0 |
| 4 | Layer 4: `[[egress]]` in the risk model, the egress wrapper, the drift rule; the 9 crates that fetch move onto it | A design PR, then one PR per Worker | $0 |
| 5 | cargo-vet trial on `secrets/service` and `forge` | A code PR; Jim decides whether to widen | $0 |

## Cost at scale

Cackle builds the project again in its own profile: 1.5 minutes for
`risk/` (85 crates) on 4 cores, cold. Our lockfiles average 166 crates
(626 at most), so about 2 to 6 minutes each, cold.

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 40 projects; 51 Cargo lockfiles) | $0 | GitHub Actions minutes, unlimited while the repo is public: about 3 more minutes per PR for the lockfiles it touches (cached builds are faster), and a nightly run of all 51 of about 2.5 hours, about 75 hours a month. If the repo goes private (about 2,000 free minutes), nightly becomes weekly (about 10 hours a month) and PR runs stay. GitLab's about 400 minutes don't fit Cackle: run it on GitHub only | Phases 1 to 3: 4 to 6 sessions. Phase 4: 1 design session and about 9 small ones. Upkeep: a few minutes per dependency PR that trips a check |
| 5x (about 200 projects, 250 lockfiles) | $0, if a private repo drops full runs to monthly | Public: nightly about 12 hours a run, so shard it. Private: weekly about 50 hours a month, over the free 2,000 minutes, so only PR runs plus a monthly full run | Same build. Allow-list changes grow with dependency PRs: about 1 session a week for a risk actor reviewing them |
| 100x (about 4,000 projects) | Runner time would pass the free tier unless the repo stays public; a self-hosted runner seat (forge decision 0009) would need Jim's sign-off and a cost line | Full runs must be sharded and incremental (only lockfiles whose dependencies changed) | A standing risk actor for allow-list and cargo-vet audit review, 3 to 5 sessions a week |

## Downsides

- **It is a floor, not a proof.** Cackle's own README says a proc macro
  can notice it is being checked and change its output, and code behind
  a feature or target we don't build isn't seen. Clippy only sees calls
  by name, so we must list every escape hatch, and a new one in a
  dependency's API won't be on the list until we add it.
- **Cackle doesn't see wasm.** The code that only builds for Workers is
  covered by Clippy and the runtime wrapper, not by Cackle.
- **One maintainer.** Cackle has one main author and a slow release
  pace. If it stops, layer 2 stops at the last working version; cargo-vet
  and cargo-scan are the fallbacks.
- **Noise on dependency updates.** Some updates add a permission for
  a good reason (a crate starts reading an env var for a setting). Each
  one is a small reviewed change; Dependabot PRs that trip it won't be
  auto-approved.
- **CI time.** Another build per changed lockfile. The numbers are above;
  it is the main cost, and it runs on GitHub only.
- **`expect` lines can be added by an attacker too.** That is why adding
  one is labeled `needs-human`: the label, not the lint, is the control.

## Not in scope

- Formal verification (Kani): its own standard and thread.
- `unsafe` in our code: already forbidden (LIN-002).
- Secrets in commits (SEC-001), vulnerable versions (SEC-003), and
  licenses: existing checks.
- npm and TypeScript code: few files and covered by CodeQL on every PR;
  a similar allow-list for npm is a later question if that code grows.
- Signed and reproducible builds (proving the deployed Worker is the one
  CI built): a separate supply-chain plan.
