# 0002. A generic claims API in pane, on one shared D1 store segmented by project

- Status: Proposed (Jim agreed in the project thread, 2026-12-07 01:00 UTC: "I think that is probably good"; accepted when he approves its PR)
- Decided by: Jim
- Date: 2026-12-07
- Asked by: Jim ([agent assignment issue](../../../genai/docs/plans/2026-12-work-prioritization.md), 2026-12-06)
- Builds on: [genai decision 0002](../../../genai/docs/decisions/0002-work-prioritization.md) (the thread cap),
  [decision 0021](../../../standards/docs/decisions/0021-tenant-scoped-product-data.md) (tenant-scoped shared data, widened here),
  [decision 0004](../../../standards/docs/decisions/0004-database-engine.md) (D1 when a hosted database is needed),
  [pane decision 0001](0001-internal-sign-in.md) (Cloudflare Access)

## Context

Jim, 2026-12-06: "I think the prioritization feature also needs an
assignment feature so that if multiple agents are working they don't
conflict with each other. Agents can register their existence and then
assign or unassign themselves from a project." Today the only guard is
the coordinator passing `--working` and `--skip` to `chores next-task`,
which lives in one session's head.

Three answers from Jim on 2026-12-07 shaped where it lives:

1. "pane will likely need a database eventually anyway, so we should
   probably make this a generic api that anyone that wants to stake claim
   to a project can use. Agents would just be one consumer."
2. "Why would the broker be involved in this at all other than issuing
   tokens?" The secrets broker issues tokens and nothing else.
3. "Okay maybe we use one store, but with segmented databases. Like have
   a single d1 store in shared-pane but each project gets its own
   database within that store?"

D1 has no store that contains databases: an account holds a flat list of
databases, 10 on the free plan, 500 MB each, 5 GB and 100,000 rows
written a day in all (`standards/radar/limits.toml`).

## Options

| Option | Money now | Isolation | Verdict |
| --- | --- | --- | --- |
| One D1 database per project | $0 for the first ~8, then Workers Paid ($5+/month) | Strongest: own binding, backups, export | Doesn't fit: 37 projects, 10 free databases |
| **One shared `jimhillr-store` D1, a segment per project (chosen)** | **$0** | **By table prefix, migrations table and binding owner, with a test** | **Fits Jim's "one store, segmented"** |
| A Durable Object in the secrets broker | $0 | Strong | Ruled out by Jim: the broker only issues tokens |
| A data branch or the shared project folder | $0 | n/a | A push per heartbeat floods the forges; the folder is Claude-only with no safe locking |

## Decision

1. **The claims API is pane's.** pane's Worker serves `/api/claims/<op>`
   (`register`, `heartbeat`, `claim`, `release`, `leave`, `list`). A
   holder is an `agent`, a `person` or a `tool`; it registers, claims a
   project and optionally one item (an issue file), and keeps the claim
   by heartbeat. A lease lapses after 30 minutes without one (a day for a
   person), freeing the claim. A project takes at most 2 holders unless
   the claim names its own cap (genai decision 0002), and an item takes
   one. Each check is inside one SQL statement, so racing claims can't
   both win. The holder's id is its handle and `list` never shows it.
2. **Everyone comes through Cloudflare Access.** People sign in as for the
   rest of pane and always hold as `person`. Agents and tools use an
   Access service token named in `ACCESS_ALLOWED_SERVICES`; a service
   token may use `/api/claims/` and nothing else, and never holds as a
   person.
3. **The broker only issues tokens (Jim, 2026-12-07).** It may hand out
   the pane service token the way it hands out the GitLab token; it never
   serves or proxies claims. This rule is in `secrets/AGENTS.md`.
4. **One shared store, a segment per project.** The D1 database
   `jimhillr-store` widens decision 0021's `jimhillr-products` (never
   created) from products to every project. A project's segment is its
   tables, all named `<project>_`, its own migrations folder and its own
   `<project>_d1_migrations` table; only that project's Worker binds them,
   and a test fails any statement that names another table. pane's
   `deploy:prepare` task finds or creates the database within the free
   budget and applies pane's migrations. A project moves to its own
   database with one export when it passes 100 MB, needs its own backups,
   or changes owner (`pane/docs/isolation.md`).
5. **Agents use it through `chores claims`**, and `chores next-task
   --claims` folds the live list into `--working`, `--skip` and
   `--exclude`. Skills adopt it once the service token exists.

## Consequences

- Parallel agents of any vendor, and Jim in pane, see one list of who is
  on which project, and a crashed session frees its project in 30 minutes.
- pane gets its first database, and the shared store gives later projects
  a place for runtime data without spending a database slot each.
- Agents can't use it until Jim makes the Access service token and the
  `infra` stack lets it into pane's Access application (human task and
  follow-up issues).

## Cost at scale

| Scale | Money | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (37 projects, ~5 agents) | $0 | D1 writes: ~5 agents x 6 beats an hour x 24 = ~1,000 rows a day of 100,000; 1 of 10 databases | One thread to build; a heartbeat call every 10 minutes per agent |
| 5x projects (~25 agents) | $0 | ~5,000 rows written a day; storage a few KB | Same |
| 100x projects (~500 agents, plus segments for other projects) | $0 for claims (~100,000 rows a day is the free limit, so beats go to 20 minutes); the shared store's 500 MB and writes push big segments out or to Workers Paid at $5/month | D1 rows written a day | Same per agent |

## Downsides

- Isolation between segments is by naming, a test and binding ownership,
  not by the database: D1 has no per-table permissions, so a Worker bound
  to the store could read another segment if its code tried.
- A service token is a long-lived secret Jim makes by hand; it is scoped
  to the claims routes and rotated like other hand-made secrets.
- Claims are advisory: an agent that skips `chores claims` can still pick
  a claimed project.
