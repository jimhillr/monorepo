# 0003. A job engine for deterministic scheduled jobs: not agents, not forges

- Status: Accepted
- Decided by: Jim (rule, 2026-12-14; chose "Cloudflare free (Workflows)" on the engine decision card, 2026-12-14, over Cloudflare plus Containers, a self-hosted runner first and a hosted job SaaS)
- Date: 2026-12-14
- Asked by: Jim

## Context

The weekly git host conformance check ran as a Claude scheduled task:
an agent session cloned the repo, got a token and ran `forge
conformance`, a deterministic Rust program. On 2026-12-14 it failed
because the agent's environment no longer held a GitLab token. Moving
it to a GitLab or GitHub scheduled pipeline was proposed and rejected.
Jim, 2026-12-14:

> I'm confused. Is this an agent job? I don't really want agent jobs but
> rather deterministic jobs that can ensure accuracy.

> No. Gitlab is also only a forge. I don't want this kind of thing
> running in agents or in forges. We need a job engine somewhere in our
> design standards.

Today scheduled work is spread over four kinds of runner, listed by
`chores schedules`: Claude scheduled tasks (agents), GitHub Actions
`schedule:` workflows (a forge, and they run 12 to 16 hours late here),
Worker Cron Triggers and Durable Object alarms (the gate, the merger,
Bear Down live scores), and Dependabot. Only the Cloudflare ones are
neither an agent nor a forge.

## The rule

1. **Deterministic scheduled work runs on the job engine.** A job whose
   result follows from its inputs (a check, a sync, a report, a
   rebuild, a backup) is code in the repo run by the job engine, never
   by an agent and never by a forge's scheduler. The same inputs give
   the same verdict, and every run leaves a record.
2. **Agents only do judgment work on a schedule** (choosing work,
   writing PRs, reviews, digests for Jim). An agent may read a job's
   results; it never is the job.
3. **Forges only host code, review and CI for a change** (AGENTS.md:
   GitHub and GitLab are only forges). PR CI stays on the forges; a
   schedule does not.
4. Every job is a file in the repo (below), so the inventory, the
   no-hidden-crons rule and review all see it.

## What the engine must do

- **Define jobs as files:** `<project>/jobs/<name>.toml` with the
  schedule (cron and time zone), what to run, a timeout, the
  credentials it needs (by name, never a value), where its record goes
  and who is told on a change or failure. `chores schedules` reads them
  as a new kind, `job-engine`.
- **Run on time,** with no queue lag like GitHub's crons, and retry a
  failed start once.
- **Get credentials just in time** from the broker (risk decision
  0003): a per-run token that expires within hours, scoped to the job.
- **Record every run** as a file: a JSON result committed to a data
  branch (files before databases), with the job, commit, start, end,
  verdict and the change since the last run.
- **Tell someone only on a change or a failure,** through operate's
  alert rules (decision 0002), and page when a job misses its schedule.
- **Stay vendor-neutral:** a job is a command plus a definition, so any
  seat can run it (two SaaS seats and one self-hosted, the reliability
  domain's vendor standard).

## Options

| Option | How | Money now | Limits and gaps |
| --- | --- | --- | --- |
| A. Cloudflare, free plan | A `jobs` Worker in `operate`: one Durable Object whose alarms are the scheduler (no Cron Trigger used), each run a Workflow whose steps are Rust compiled to wasm | $0 | 10 ms CPU per step on the free plan (wall time unlimited), 100 concurrent runs, no shell, git or cargo. Fits HTTP and API jobs; jobs that need a full Linux box must be rewritten to talk HTTP |
| B. Cloudflare with Containers | A plus Cloudflare Containers for jobs that need Linux (git, cargo, the `forge` binary as is) | $5 a month (Workers Paid; container use inside its included allotment at our size), a `billed` vendor budget only Jim can set | Image build and push in CD; cold starts of seconds |
| C. Self-hosted seat | The same job files run by a small Rust runner on the planned self-hosted host (Forgejo on Flux) | Host cost only, about $0 to $5 a month | Doesn't exist yet; designed and off until a trigger fires |
| D. Hosted job SaaS (Inngest, Trigger.dev, Temporal Cloud) | Their scheduler and runners | Free tiers exist; a new vendor | Needs Jim's sign-off, a second account, another place for secrets |
| E. Agents or forge schedulers | Status quo | Claude credits or CI minutes | Rejected by Jim (2026-12-14) |

## Decision

**A as the engine, C as its designed-but-off self-hosted seat, and B
only if a job truly needs Linux and Jim sets the budget.** The engine is
a dev-plane service in `operate` (it watches and checks things, like the
watchdog of decision 0002, which becomes its first set of jobs). No
product or shared-plane service ever calls it; a product that needs its
own scheduled work uses the same job-file format through a shared
library and runs it on its own origin.

For the first job, `forge conformance` push-only: its reads are already
HTTP, and its one write (the direct push to `main` that must be
refused) can be sent over git's smart HTTP protocol from Rust without a
git binary. So it fits A once that push is ported. Until the engine runs
it, the weekly check is off (below).

## Phases

1. Job file format, the `chores schedules` reader, and this rule in the
   standards (this PR).
2. The `jobs` Worker on Cloudflare free (A): scheduler, Workflow runner,
   broker credentials, run records on a data branch, alerts through
   operate.
3. Port `forge conformance` push-only to HTTP and make it the first job;
   then move the other deterministic schedules (the GitHub Actions
   `schedule:` workflows, the watchdog's checks) one PR each.
4. Design the self-hosted seat (C) and, only if a job needs it, ask Jim
   about B.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (about 30 projects, about 10 jobs) | $0 (A) | Workflows: 100 concurrent runs; Workers requests well under 100,000 a day | About 4 to 6 PRs to build phases 1 to 3, then one small PR per moved job |
| 5x (about 150 projects, about 50 jobs) | $0 (A) | 10 ms CPU per step: heavy jobs must split into more steps (1,024 a run) | One PR per new job |
| 100x (about 3,000 projects, about 1,000 jobs) | About $5 (Workers Paid) once runs pass 100,000 requests a day or need more CPU; B's container use on top only if adopted | Workers requests and Workflow concurrency | A sharding change, one or two PRs |

## Downsides

- The free plan's 10 ms CPU per step means jobs are written as many
  small HTTP-bound steps, and anything needing a shell must be rewritten
  or wait for B or C.
- Until phase 3 lands there is no weekly proof that GitLab refuses a
  push to `main`; the gate's own checks still run on every landing.
- One more dev-plane service to watch; the watchdog must alert when the
  engine itself misses a run.

## Revisit

- If more than one job needs Linux, put B's $5 a month to Jim.
- When the self-hosted host exists, turn seat C on for a drill.

## Amendment (2026-12-22, Jim): native Cron Triggers on Workers Paid

The original Durable Object alarm scheduler existed primarily to work around
Cloudflare Workers Free's 5-Cron-Trigger account limit. With Workers Paid
(\$5/month, 250 Cron Triggers per account) active, Jim chose to drop the
generic Durable Object engine, HTTP sync API, and public URL in favor of a
**private native Cloudflare Cron Worker** (`operate/job_engine`, `workers_dev = false`,
no `fetch` handler, `[triggers] crons` in `wrangler.toml`, JSON reports written
to private R2 bucket `jhr-os-p1-qkefkb4y` with 30-day retention per decision 0047).
Start with one private Cron Worker for now (Option A); split into separate
Workers by plane or project later when isolation or secret scoping requires it.
