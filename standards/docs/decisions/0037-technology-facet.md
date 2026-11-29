# 0037. Technology: a fourth facet, built on the tech radar

- Status: Proposed
- Decided by: Jim (on merging the pull request that adds this record)
- Date: 2026-11-29
- Asked by: Jim ("there is another facet to our plane/kind/domain design.
  I think technology is a third facet based on the work we have started in
  the tech radar. For example, a security domain and performance domain
  might have different needs/solution/requirements based on technology.
  Can we add a fourth facet? Design this up and suggest a proper design.")

## Context

Every project is described today by three facets:

| Facet | Question it answers | Values | Where it is set |
| --- | --- | --- | --- |
| **Plane** | Who it serves | dev, shared, product | `plane` in `docs/project.toml` ([planes.md](../planes.md)) |
| **Kind** | What sort of thing it is | service, library, tooling | `kind` in `docs/project.toml` |
| **Domain** | Which concern a rule or review belongs to | risk, cost, performance, web, secrets, deploy, forge, requirements, quality, docs and more | each domain's own folder; reviewer roles in [decision 0019](0019-review-roles.md) |

What none of them says is **what a project is built on and where it
runs**. Yet that is what most domain rules depend on:

- **Performance.** A Cloudflare Worker has a CPU budget per request and
  cold starts; a static Pages site has a bundle budget and Core Web
  Vitals; a Rust CLI has build time and start-up time; a library has
  neither, only its benchmarks.
- **Risk** (to end users). A Worker needs CORS, CSP on what it serves,
  secret bindings and input limits; a static site needs CSP and SRI and has
  no secrets at all; a CLI needs safe file handling; a GitHub Actions
  workflow needs pinned actions and least-privilege tokens (zizmor).
- **Cost.** Each host meters something different (Worker requests and CPU,
  D1 rows read, R2 operations, Actions minutes), so each needs its own
  limits from `standards/radar/limits.toml`.

Today those differences are written as prose inside each domain's
standard ("for Workers, ..."), and nothing says which of them apply to a
given project. Agents and audits work it out again on every run.

The tech radar ([tech-radar.md](../tech-radar.md),
`standards/radar/radar.json`) already lists 78 blips (62 technologies, 16
vendors) with exemplar projects, and `standards/radar/detectors.toml`
already maps files in a project to the vendor blips they imply. So the
facet has a natural home: its values come from the radar.

## Options

What is one technology value?

1. **A language** (Rust, TypeScript). Too coarse: almost everything is
   Rust, and a Rust Worker and a Rust CLI have little in common for
   performance or risk.
2. **A host** (Cloudflare Workers, Pages, GitHub Actions). Close, but a
   library has no host, and the rules for a Dioxus wasm app differ from
   those for a plain static page on the same host.
3. **Any radar blip** (Rust, Tokio, anyhow, Clap, Dioxus...). Too fine: 78
   values, most of which change no domain rule (anyhow has no security or
   performance profile of its own).
4. **A runtime: a radar blip marked as a technology the domains write
   rules for** (recommended). A small, closed set, about a dozen, each the
   answer to "what runs this code, and where": a Cloudflare Worker, a
   Cloudflare Pages static site, a Dioxus wasm app in the browser, a Rust
   command-line binary, a Rust library crate, a GitHub Actions workflow,
   OpenTofu, D1, R2, a native or game binary (Bevy). A project lists
   every one it uses, since a project is often a Worker plus a Dioxus app
   plus D1.

## Decision

Option 4. **Technology** is the fourth facet: what a project (or a part of
one) is built on and where it runs. Its values are **runtimes**, which are
radar blips with `"runtime": true`.

### 1. The values live in the radar

`radar.json` gets a `runtime` field (default false) and a short `id` on
each runtime blip, so the id never changes when the display name does.
The starting set (ids are what projects write):

| Id | Blip | Domains that write rules for it |
| --- | --- | --- |
| `worker` | Cloudflare Workers | risk, performance, cost, secrets, operate |
| `pages` | Cloudflare Pages (static files) | web, risk, performance, cost |
| `dioxus-web` | Dioxus compiled to wasm, in the browser | web, performance, quality |
| `d1` | Cloudflare D1 | risk, cost, performance, data |
| `r2` | Cloudflare R2 | risk, cost |
| `rust-cli` | Rust command-line binary (Clap) | quality, performance, risk |
| `rust-lib` | Rust library crate | quality, risk (dependencies) |
| `actions` | GitHub Actions workflow | risk, secrets, cost, forge |
| `gitlab-ci` | GitLab CI job | risk, secrets, cost, forge (needs its radar blip first) |
| `opentofu` | OpenTofu with terrars | secrets, risk, cost |
| `native` | Native or game binary (Bevy, desktop, mobile) | performance, quality |
| `typescript` | TypeScript and Node.js (exceptions only) | quality, risk |

Adding, renaming or dropping a runtime is a radar change, so it follows
the radar's existing rule: the same PR updates `radar.json`. Only Adopt
and Trial blips can be runtimes a project uses; using an Assess or Hold
runtime is a finding.

### 2. Projects declare it in `docs/project.toml`

Next to `plane` and `kind`:

```toml
plane = "product"
kind = "service"
technology = ["worker", "dioxus-web", "d1"]
```

It is a list, unlike plane and kind, because a project usually has
several. A part of a project that differs (a `web/` folder, a `worker/`
folder) can say its own in its own `project.toml`, the same way parts say
their own kind.

The declaration is checked against what the project's files show:
`detectors.toml` gets a `runtime` key on each detector (a `wrangler.toml`
with `main` means `worker`, `pages_build_output_dir` means `pages`,
`[[d1_databases]]` means `d1`, a `[[bin]]` with Clap means `rust-cli`, a
`.github/workflows/<project>*.yml` means `actions`, and so on). A new
`chores technology` command (Rust, in the existing `chores` admin CLI)
fails a project whose files show a runtime its `project.toml` doesn't
list, or that lists one nothing in its files shows (TECH-001), or that
lists a runtime that isn't Adopt or Trial (TECH-002). Declared and
checked, rather than only detected, so a person reading `project.toml`
sees the answer, and the check stops it from going stale.

### 3. Domain rules say which runtimes they apply to

A domain keeps owning its rules in its own folder (the domain-owned docs
rule). What changes is that a rule that only holds for some runtimes says
so, instead of burying "for Workers" in prose:

- In Markdown standards, a rule heading or table row gets an `Applies to:`
  line with runtime ids, for example `PERF-101 Worker CPU p99 <= 5 ms.
  Applies to: worker.`
- In TOML budgets and checks (`docs/performance.toml`,
  `docs/threat.toml`, `limits.toml`), a table or key may carry
  `runtime = "worker"`.
- A rule with no `Applies to:` holds for every runtime.

This gives a **domain by runtime matrix**: every cell is the set of rules
a domain holds a runtime to. `chores technology matrix` prints it from
those markers, and `tech-radar.md` gets a generated "Rules by runtime"
section that links each runtime to its rules in every domain. An empty
cell that should not be empty (a `worker` with no risk rules) is a
finding for that domain, and becomes an issue file in the domain's
`issues/`, the same continuous loop as evals and quality.

So "what must this project meet?" is answered mechanically: the rules of
every domain that apply to any runtime in its `technology` list, filtered
by its plane and kind where a rule says so.

### 4. Agent actors

No actor per runtime. Twelve more lenses would split the credits thin and
duplicate the domain actors. Instead:

- **Domain actors use it.** When a domain actor (risk, performance, cost,
  web, secrets, operate) picks a target, it reads the target's
  `technology` list and runs only that runtime's cell of its rules. That
  makes each run shorter and the findings sharper, and it can pick
  "longest unchecked (project, runtime)" rather than only "longest
  unchecked project".
- **One `technology` actor**, `lens = "technology"`, scope `all`, owns the
  facet itself: projects whose declarations drift from their files, use
  of Assess or Hold runtimes, empty matrix cells, versions behind the
  radar (Dioxus 0.6 against 0.7, for example), and exemplars that no
  longer use their blip. It runs a new `tech-drift` audit from the audit
  catalog. It counts as dev-plane work, not product work, under the
  product share rule.

`actors.toml` gains `"technology"` as a lens and a `runtime` scope value
(for example `scope = { runtime = "worker" }`), so a later actor can be
pointed at one runtime if a cell needs a focused push.

### 5. Reviewer roles

No new reviewer roles. Decision 0019 says every role belongs to exactly
one domain, and a technology is not a domain: a Worker's security is
still the risk domain's call. Technology becomes a **scope**, beside the
repo, a plane and a project, so a grant can read "Dana is
`performance-reviewer` for `worker`" or "Sam is `risk-reviewer` for
`actions`". A PR touches a runtime when it changes files in a project (or
part) that lists it. Today every role is Jim and every grant is over the
whole repo, so nothing changes for him; the scope is there for the day a
second person knows Workers better than Rust CLIs.

### 6. The glossary

`glossary.md` gets **Technology** and **Runtime** entries (added in this
PR). "Stack" is not used for this, since the glossary already uses
"layer of the stack" for planes, and neither is "tier" or "platform".

## Consequences

- Domain rules that already exist stay where they are; they gain
  `Applies to:` markers as their domains touch them. No big-bang rewrite.
- `project.toml` gets one more field in every project. Projects that
  don't have it yet go in their own `[pending]` table, as other fields do,
  and the baseline only shrinks.
- The radar becomes the one list of what we build on, and each entry
  links to what every domain asks of it, which also makes it the place a
  new project looks first.
- Adding a runtime (say, Durable Objects) now means asking each domain
  what it requires, which is a little more work up front and the point of
  the facet.

## Cost

All of it is files in the repo and a Rust check in `chores`, run in the
CI of the projects a change touches. No vendor, no service, $0.

| | Now (about 25 projects) | 5x (about 125) | 100x (about 2,500) |
| --- | --- | --- | --- |
| Money | $0 | $0 | $0 |
| CI time | `chores technology` reads each changed project's `project.toml` and tracked files: well under a second per project, inside existing CI jobs, so no new runner minutes | the same per change; only changed projects run | the same per change; the weekly whole-repo audit grows to tens of seconds, still inside GitHub's and GitLab's included minutes |
| Free-tier limits | none touched | none touched | none touched |
| Claude Code credits (of $25 a month) | building it: about 3 small MRs (radar fields and detectors, `chores technology`, `Applies to:` markers for the first two domains), roughly one session each; then one `technology` actor run a week | the same build; more actor runs over more targets, which shortens domain runs that would otherwise re-derive the runtime | the matrix needs a person or agent per domain to keep cells full; the per-run saving grows with project count, so it should pay for itself in actor credits |

## Downsides

- **The runtime list could grow into the blip list.** Guard: a blip becomes
  a runtime only when at least one domain writes a rule that applies to
  it and nothing else on the list.
- **Detectors miss things,** so TECH-001 could fail a correct
  declaration. Guard: a project can list a runtime with a one-line reason
  under `[technology.reasons]`, which the check accepts.
- **Rules split by runtime can drift apart** (a risk rule for `worker`
  that should also hold for `pages`). The `technology` actor's
  matrix review is where that gets caught.

## Rollout

1. Radar: `runtime` and `id` fields on the runtime blips, a GitLab CI
   blip, and `runtime` keys on detectors (standards).
2. `chores technology` (check, matrix), TECH-001 and TECH-002 in the
   audit, `technology` in every project's `project.toml` or its
   `[pending]` table.
3. `Applies to:` markers in the performance and risk standards first,
   since those are the two Jim named, then the generated "Rules by
   runtime" section in `tech-radar.md`.
4. The `technology` actor, the `tech-drift` audit and the runtime scope in
   `actors.toml`; the technology scope in `standards/reviewers.toml` when
   review roles phase 2 builds it.

Each step becomes an issue file in `standards/issues/` when this record is
accepted.
