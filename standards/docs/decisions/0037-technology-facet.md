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
   library has no host.
3. **A runtime**: a hand-picked dozen blips (Worker, Pages, Dioxus web,
   D1, Rust CLI...). Small, but someone has to keep the list and decide
   what belongs on it.
4. **Every radar blip** (chosen). All 78 today: languages, frameworks,
   crates, tools, hosts and vendors. The most precise, and the radar
   already exists, so there is no second list to keep.

Jim, 2026-11-29: "Lets use all the tech radar stuff. It's a lot but that's
okay."

## Decision

Option 4. **Technology** is the fourth facet: what a project (or a part of
one) is built on and where it runs. Its values are the **tech radar
blips**, all of them. The size is handled by never maintaining anything
by hand: a project's technologies are detected from its files, and the
table of rules by technology is generated.

### 1. The values are the radar

Each blip in `radar.json` gets a short, stable `id` (`rust`, `dioxus`,
`tokio`, `clap`, `cloudflare-workers`, `cloudflare-d1`, `github-actions`,
`opentofu`, `posthog`...), so the id never changes when the display name
does. Blips for techniques and policies (decision records, one file per
issue, free tiers only) are values too; they apply to every project and
are rarely detected, which is fine.

Adding, renaming or dropping a technology is a radar change and follows
the radar's existing rule: the same PR updates `radar.json`. A project
using an Assess or Hold blip is a finding (TECH-002).

### 2. Detected, not declared

Nobody types a list of 78 possible values into each project. Instead the
radar's detectors find them:

- **Crates and npm packages.** Every blip that is a crate or package gets a
  `crates = ["tokio"]` or `npm = ["typescript"]` key. A new
  `chores technology` command reads each project's `Cargo.toml` and
  `package.json` dependencies and maps them to blips. Most technology blips
  are crates, so this covers most of the radar with one generic rule
  instead of one detector each.
- **Hosts, vendors and tools.** These reuse `detectors.toml`, which already
  maps files (a `wrangler.toml`, a D1 binding, a workflow, a vendor host) to
  vendor blips for the cost check. Each detector gets the blip `id` it
  implies, and the few tools with no detector yet (mise, lefthook, Marp,
  Playwright) get one by file name (`mise.toml`, `lefthook.yml`, a Marp
  front matter line, a Playwright config).
- **The result is generated.** `chores technology` writes each project's
  list to `docs/technology.json` (generated, like the radar tables; never
  edited by hand) and the audit fails if it is stale, the same way the
  radar tables are checked today. Generating it in CI rather than
  committing it is also possible; committing it makes a project's
  technologies readable without running anything and shows a change in
  the diff, so a PR that adds a technology says so.
- **A part says its own.** The list is per project and per part (a
  `web/` or `worker/` folder with its own `Cargo.toml`), since detection
  already works per manifest.
- **Overrides only for what files can't show.** `docs/project.toml` may
  carry `technology.extra = [...]` and `technology.not = [...]`, each with a
  one-line reason, for the rare miss. That is the only hand-kept part.

The radar's `exemplars` then come from the same scan: `chores technology`
can list every project using each blip, so exemplars stop drifting and the
radar page can show "used by" counts.

### 3. Domain rules say which technologies they apply to

A domain keeps owning its rules in its own folder (the domain-owned docs
rule). A rule that only holds for some technologies says so, instead of
burying "for Workers" in prose:

- In Markdown standards, a rule gets an `Applies to:` line with blip ids,
  for example `PERF-101 Worker CPU p99 <= 5 ms. Applies to:
  cloudflare-workers.`
- In TOML budgets and checks (`docs/performance.toml`,
  `docs/threat.toml`, `limits.toml`), a table or key may carry
  `technology = "cloudflare-workers"`.
- A rule with no `Applies to:` holds for every project.

This gives a **domain by technology matrix**, generated by
`chores technology matrix` from those markers and shown as a "Rules by
technology" section in `tech-radar.md`. With 78 blips and a dozen domains
most cells are empty, and that is expected: anyhow has no performance
rules of its own. An empty cell is a finding only where the blip is a
host, runtime or data store (its radar quadrant is Platforms, or it is a
vendor) and the domain is risk, performance, cost or secrets. Those
findings become issue files in the domain's `issues/`, the same
continuous loop as evals and quality.

So "what must this project meet?" is answered mechanically: every rule
whose `Applies to:` names a technology in the project's generated list,
plus every rule with none, filtered by plane and kind where a rule says
so.

### 4. Agent actors

No actor per technology: 78 lenses would split the credits thin and
duplicate the domain actors. Instead:

- **Domain actors use it.** When a domain actor (risk, performance, cost,
  web, secrets, operate) picks a target, it reads the target's
  `docs/technology.json` and checks only the rules that apply, and it can
  pick "longest unchecked (project, technology)" rather than only
  "longest unchecked project".
- **One `technology` actor**, `lens = "technology"`, scope `all`, owns the
  facet: Assess or Hold blips in use, empty cells that should not be
  empty, versions behind the radar (Dioxus 0.6 against 0.7, for example),
  dependencies no blip covers (a candidate new blip, proposed as a radar
  change), and overrides whose reasons no longer hold. It runs a new
  `tech-drift` audit from the audit catalog. It counts as dev-plane work,
  not product work, under the product share rule.

`actors.toml` gains `"technology"` as a lens and a `technology` scope
value (for example `scope = { technology = "cloudflare-workers" }`), so a
later actor can be pointed at one blip if a cell needs a focused push.

### 5. Reviewer roles

No new reviewer roles. Decision 0019 says every role belongs to exactly
one domain, and a technology is not a domain: a Worker's security is
still the risk domain's call. Technology becomes a **scope**, beside the
repo, a plane and a project, so a grant can read "Dana is
`performance-reviewer` for `cloudflare-workers`". A PR touches a
technology when it changes files in a project (or part) whose generated
list has it, or when it adds the technology. Today every role is Jim and
every grant is over the whole repo, so nothing changes for him.

### 6. The glossary

`glossary.md` gets a **Technology** entry (added in this PR). "Stack" is
not used for this, since the glossary already uses "layer of the stack"
for planes, and neither is "tier" or "platform".

## Consequences

- Upkeep stays near zero: adding a crate to a project adds its
  technology without anyone writing it down, and adding a blip with a
  `crates` key finds every project that uses it.
- Domain rules that already exist stay where they are and gain
  `Applies to:` markers as their domains touch them. No big-bang rewrite.
- The radar becomes the one list of what we build on, with who uses each
  entry and what every domain asks of it.
- A dependency that no blip covers is visible for the first time, which
  will surface a backlog of small radar additions. That is the
  `technology` actor's work, at its own pace.

## Cost

All of it is files in the repo and a Rust check in `chores`, run in the
CI of the projects a change touches. No vendor, no service, $0.

| | Now (about 25 projects) | 5x (about 125) | 100x (about 2,500) |
| --- | --- | --- | --- |
| Money | $0 | $0 | $0 |
| CI time | `chores technology` parses each changed project's manifests and scans its tracked files, as the cost check already does: about a second per project, inside existing jobs | the same per change; only changed projects run | the same per change; the weekly whole-repo audit grows to about a minute, still inside GitHub's and GitLab's included minutes |
| Free-tier limits | none touched | none touched | none touched |
| Claude Code credits (of $25 a month) | building it: about 3 small MRs (blip ids and `crates` keys, `chores technology` with the generated lists, `Applies to:` markers for performance and risk), roughly one session each; then one `technology` actor run a week | the same build; the generated lists make domain actor runs shorter | upkeep is still detection, not people; the matrix grows only as domains write rules, so cost tracks rule writing, not project count |

## Downsides

- **78 values is a lot to read.** Guard: the generated list is ordered by
  quadrant, and the matrix hides blips with no rules in any domain.
- **Detectors miss things or over-count** (a crate in `dev-dependencies`
  only). Guard: dev-only dependencies are tagged as such in the list, and
  `technology.extra` and `technology.not` with reasons cover the rest.
- **Rules split by technology can drift apart** (a risk rule for
  `cloudflare-workers` that should also hold for `cloudflare-pages`). The
  `technology` actor's matrix review is where that gets caught.

## Rollout

1. Radar: an `id` on every blip, `crates` and `npm` keys on the blips that
   are packages, and blip ids on detectors (standards).
2. `chores technology` (scan, matrix), the generated
   `docs/technology.json` in every project, TECH-001 (stale list) and
   TECH-002 (Assess or Hold in use) in the audit, and exemplars generated
   from the scan.
3. `Applies to:` markers in the performance and risk standards first,
   since those are the two Jim named, then the generated "Rules by
   technology" section in `tech-radar.md`.
4. The `technology` actor, the `tech-drift` audit and the technology
   scope in `actors.toml`; the technology scope in
   `standards/reviewers.toml` when review roles phase 2 builds it.

Each step becomes an issue file in `standards/issues/` when this record is
accepted.
