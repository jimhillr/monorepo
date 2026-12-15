# 0002. Scorecards: every monitored standard is a name, a rule and a metric, served by pane

- Status: Accepted (Jim approved PR 1620, 2026-12-14; amended the same day for the README snapshot)
- Decided by: Jim (asked for the shape, 2026-12-14; this record needs his approval)
- Date: 2026-12-14
- Asked by: Jim
- Builds on: [operate 0003](../../../operate/docs/decisions/0003-job-engine.md)
  (job engine and its run records),
  [pane 0001](0001-internal-sign-in.md) (Access in front of pane),
  [jimhillr 0001](../../../jimhillr/docs/decisions/0001-dev-plane-data-model.md) (the `Domain` enum),
  [genai 0003](../../../genai/docs/decisions/0003-claims-in-the-repo.md)
  (live state on a data branch)
- Replaces, in phases: [standards/repo-health.toml](../../../standards/repo-health.toml)
  and the GitHub workflow badges in the root README

## Context

Jim, 2026-12-14:

> For each badge in pane, maybe we just create a generic scorecard system
> where any standard we want to monitor has a name/rule/metric and stored
> in some pane backend. Then to surface into GitHub we just expose a pane
> endpoint somehow.

Today the README's "Repo health" badges are GitHub Actions workflow
badges and two SVGs on GitHub data branches, listed in one shared file,
`standards/repo-health.toml`, which pane also reads at build time. That
has four problems:

1. **GitHub as more than a forge.** A badge's verdict is GitHub's run
   status and its link goes to GitHub, against "GitHub is only a forge"
   (AGENTS.md). Scheduled workflows are moving off forges anyway
   (operate 0003), which leaves their badges with nothing to show.
2. **A badge says "the workflow ran", not "the standard holds".** A green
   Licenses badge means the job exited 0, not how many findings there are
   or whether they went up.
3. **One big shared file** every PR appends to, against "Small files".
4. **Pane is only as fresh as its last deploy**: it reads the file and
   the eval branch when pane is rebuilt.

## Decision

Jim, 2026-12-14, on whether any badge may be public: "Nothing should be
public. We should secure the endpoints somehow." So every scorecard
route and every scorecard value is behind sign-in, and nothing about a
standard's state leaves pane unauthenticated.

1. **A scorecard is one TOML file in the project that owns the
   standard:** `<project>/scorecards/<id>.toml`. It holds:
   - `name`: what people see ("License audit").
   - `domain`: one `Domain` from `jimhillr/model` (rolls up into the
     domain scorecards on Today, pane issue
     [compute-domain-scorecards](../../issues/compute-domain-scorecards.md)).
   - `rule`: the rule ID(s) it watches (`LIC-001`) and a link to the
     standard, so every scorecard points at a written rule.
   - `metric`: `kind` (`pass`, `count`, `percent` or `age`), the unit,
     and which way is better.
   - `thresholds`: green, amber and red, in the metric's unit.
   - `source`: the job (operate 0003 `<project>/jobs/<name>.toml`) and
     the key in its run record that carries the value.
   - `stale_after`: how old a value may get before the card goes grey.

   The file says what is watched and how, never the current value, so
   it is safe in the repo. `chores scorecards` lists and checks them
   (each names a real rule, a real job and a known domain) in the audit.
2. **Values come from job runs, never from a forge's run status.** A job
   reports its metrics with its run (`"metrics": {"findings": 3}`).
3. **Values stay out of git while the repository is public.** The
   repository is public on GitHub today (forge decision 0009 plans to
   make it private), so a value on a data branch would be public. Until
   then the job engine keeps each run's metrics in its own Durable
   Object storage (SQLite, free plan), which only pane reads, over a
   service binding (both dev plane). This is the "decision saying why
   files can't do it" that files-before-databases asks for: files would
   publish the values. When the repository is private on every forge, the
   metrics move into the run records on the data branch and the Durable
   Object becomes a cache rebuilt from them.
4. **Pane serves each scorecard behind Cloudflare Access only** (pane
   decision 0001, failing closed): a `/scorecards` page and a
   `/scorecards/<id>` page with the light, the value, the rule,
   thresholds and history, and the projects that make it worse;
   `GET /api/scorecards` and `/api/scorecards/<id>` return the same as
   JSON; `GET /api/scorecards/<id>.svg` renders a badge in Rust for pane
   itself. No Access bypass, no public surface, no third-party badge
   service.
   - **People** sign in through Access, as for the rest of pane.
   - **Agents and jobs** read the JSON with a short-lived Access service
     token minted per session or run by the broker (risk decision 0003,
     secrets decision 0004), declared and approved in pane like every
     permission (iam 0001). No standing token.
5. **The forges show a committed snapshot, not a live badge** (Jim,
   2026-12-14, amended the same day: "just update and auto-approve a
   readme update via the runner so the readme isn't a live link but
   rather just a snapshot", then chose "Snapshot now, skip risk scores").
   A job on the engine regenerates the README's scorecard table (name,
   light, value, as of when, and a link to the pane page) and commits it
   as a generated change that is auto-approved under
   [forge decision 0010](../../../forge/docs/decisions/0010-generated-changes.md).
   The forges then show plain text from the repository, with no image
   fetched from pane. **Risk-domain scorecards are left out** of the
   snapshot while the repository is public: they show only on pane. This
   is the one exception to point 3: Jim accepted that non-risk values go
   public in the README. The GitHub workflow badges go as their
   scorecards land. (Actions run logs stay public until forge decision
   0009 makes the repository private; that is outside this decision.)
6. **The standard as a whole stays vendor-neutral.** A scorecard is a
   file plus a job's reported metrics, so the self-hosted seat of the
   job engine and pane can serve the same routes.

### Example

```toml
# standards/scorecards/licenses.toml
name = "License audit"
domain = "quality"
rule = ["LIC-001", "LIC-006"]
standard = "../docs/licenses.md"
stale_after = "8d"

[metric]
kind = "count"
unit = "findings"
better = "lower"

[thresholds]
green = 0
amber = 1
red = 5

[source]
job = "standards/jobs/licenses.toml"
key = "findings"
```

## Options

| Option | Where values live | Money now | Why not |
| --- | --- | --- | --- |
| **A. Definitions in repo files, values in the job engine's Durable Object, pane serves everything behind Access (chosen)** | Private Durable Object storage until the repo is private, then the data branch | $0 | Values live outside git for now; README shows a link, not a live badge |
| B. Public badge routes through an Access bypass | Data branch | $0 | Ruled out by Jim (2026-12-14): nothing public |
| C. Values on the data branch now | Public git | $0 | Publishes every value while the repository is public |
| D. Pane rebuilt after each run | Static assets in pane | $0, but CI minutes per run | A forge run per result, the dependence we are removing |
| E. A D1 table in pane | Hosted database | $0 | A second store beside the job engine's, for the same values |
| F. Keep GitHub badges, or a badge SaaS (shields.io) | GitHub or a new vendor | $0 | Public, GitHub beyond a forge or a new vendor, and only "did it run" |

## Phases

1. Format and checker: the scorecard file, `chores scorecards` (list and
   check), and this rule in the standards.
2. Pane routes: the pages, JSON and SVG behind Access, reading the job
   engine's metrics store (operate 0003 phase 2 first), and the broker's
   per-run Access service token for agents and jobs (a permission Jim
   approves in pane).
3. Move each repo-health row to a scorecard as its job moves onto the
   engine (operate 0003 phase 3), one PR each, removing its GitHub badge;
   when the last row moves, the README's tables are replaced by the
   generated snapshot (point 5) and `standards/repo-health.toml` and HLT-001 retire.
4. Domain scorecards on Today roll up from the per-standard scorecards
   (pane issues `compute-domain-scorecards`, `show-domain-scorecards-today`).
5. When forge decision 0009 makes the repository private on every forge,
   move the metrics into the run records on the data branch, and add
   the risk-domain scorecards to the README snapshot.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects, about 25 scorecards) | $0 | Access: free for up to 50 users; Workers and Durable Object requests far under 100,000 a day, since only signed-in people and agents read | About 4 PRs for phases 1, 2 and 4, then one small PR per moved row |
| 5x (about 150 projects, about 125 scorecards) | $0 | Same; Durable Object storage well under 5 GB | One PR per new scorecard |
| 100x (about 3,000 projects, about 2,500 scorecards) | $0, or about $5 (Workers Paid) if job runs pass 100,000 Durable Object writes a day | Durable Object writes and Workers requests | One PR to shard the metrics store by project |

## Downsides

- The README snapshot is only as fresh as its last generated commit, and
  it makes non-risk values public while the repository is; risk ones
  show only on pane.
- Values live outside git until the repository is private, so an agent
  needs a service token, not a clone, to read them.
- Scorecards are only as fresh as the last job run, and go grey when a
  job stops, which makes a stopped engine very visible.
- Until a workflow moves to the job engine, its row stays a public
  GitHub badge.

## Revisit

- If a scorecard needs a value no job produces (a live probe, an
  analytics number), add a job for it rather than a second source kind.
- When the repository goes private (forge 0009), do phase 5.
