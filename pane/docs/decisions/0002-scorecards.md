# 0002. Scorecards: every monitored standard is a name, a rule and a metric, served by pane

- Status: Proposed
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
   - `public`: whether the badge may be served without sign-in (below).
   - `stale_after`: how old a value may get before the card goes grey.

   `chores scorecards` lists and checks them (each names a real rule, a
   real job and a known domain) in the audit, and generates the README's
   badge table, so no hand-edited list remains.
2. **Values come from job run records, never from a forge's run status.**
   A job writes its metrics into the run record it already leaves on the
   job engine's data branch (`"metrics": {"findings": 3}`). Files on that
   branch are the source of truth: the history, the trend and the audit
   trail, readable by any agent with git.
3. **Pane's backend keeps only the latest value per scorecard,** as a
   cache it can rebuild from the branch: the job engine's Durable Object
   already holds each job's last run, and pane reads it over a service
   binding (both dev plane, so allowed by the planes rules). No database:
   the cache holds nothing the branch doesn't.
4. **Pane serves each scorecard three ways:**
   - `GET /scorecards/<id>.svg`: a badge pane renders itself in Rust
     (name, light, headline value), cached at the edge for five minutes.
     No third-party badge service.
   - `GET /scorecards/<id>.json`: the same, for agents and other tools.
   - `/scorecards/<id>` page behind Access: rule, thresholds, history
     from the branch, and the projects that make it worse.

   The README (on either forge) embeds the `.svg` and links to the pane
   page, so GitHub only displays an image; nothing there is its verdict.
5. **Public only where it harms no user.** Forges fetch README images
   anonymously, so the two badge routes need an Access bypass, a
   permission change Jim approves in pane (iam 0001) and a new entry in
   the public surfaces inventory. `public = false` is the default for the
   risk domain: a red "advisories" badge tells an attacker where to look,
   so those routes answer 404 and the README shows plain text linking to
   pane. Everything else defaults to public; each file says so in review.
6. **The standard as a whole stays vendor-neutral.** A scorecard is a
   file plus a run record, so the self-hosted seat of the job engine and
   pane can serve the same routes from the same branch.

### Example

```toml
# standards/scorecards/licenses.toml
name = "License audit"
domain = "quality"
rule = ["LIC-001", "LIC-006"]
standard = "../docs/licenses.md"
public = true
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
| **A. Files + run records on a data branch, latest cached in the job engine's Durable Object, pane serves badges (chosen)** | Repo and data branch; cache rebuildable | $0 | Pane's badge depends on the job engine being up (it serves the last cached value and goes grey when stale) |
| B. Same files, pane rebuilt after each run | Static assets in pane | $0, but CI minutes per run | A forge run per job result: the dependence we are removing, and minutes of lag |
| C. A D1 table in pane | Hosted database | $0 | Files before databases: the branch already holds every value |
| D. Workers KV as the cache | KV | $0 | Free KV allows 1,000 writes a day: hourly jobs at 5x hit it |
| E. Keep GitHub badges, or a badge SaaS (shields.io) | GitHub or a new vendor | $0 | GitHub beyond a forge, or a new unapproved vendor, and still only "did it run" |

## Phases

1. Format and checker: the scorecard file, `chores scorecards` (list,
   check, generate the README table), and this rule in the standards.
2. Pane routes: the SVG and JSON routes reading the job engine's cache,
   the Access page, and the Access bypass for the two public routes (a
   permission change Jim approves; public surfaces entry in the same PR).
3. Move each repo-health row to a scorecard as its job moves onto the
   engine (operate 0003 phase 3), one PR each; when the last row moves,
   `standards/repo-health.toml` and HLT-001 retire.
4. Domain scorecards on Today roll up from the per-standard scorecards
   (pane issues `compute-domain-scorecards`, `show-domain-scorecards-today`).

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects, about 25 scorecards) | $0 | Workers requests: badge views are edge-cached for 5 minutes, so at most about 7,200 Worker calls a day for 25 badges | About 4 PRs for phases 1, 2 and 4, then one small PR per moved row |
| 5x (about 150 projects, about 125 scorecards) | $0 | Same, about 36,000 a day at worst, under 100,000 | One PR per new scorecard |
| 100x (about 3,000 projects, about 2,500 scorecards) | About $5 (Workers Paid) if badge calls pass 100,000 a day; a longer cache time avoids it | Workers requests, then Durable Object requests | One PR to batch the cache by project |

## Downsides

- Badges are only as fresh as the last job run, and go grey when a job
  stops, which is the point but makes a stopped engine very visible.
- Two public routes on pane, a dev-plane tool behind Access until now;
  the bypass must stay limited to them and is watched by the public
  surfaces check.
- Until a workflow moves to the job engine, its row stays a GitHub badge,
  so the README mixes both for a while.

## Revisit

- If a scorecard needs a value no job produces (a live probe, an
  analytics number), add a job for it rather than a second source kind.
- If badge views ever threaten the free plan, lengthen the edge cache
  before paying.
