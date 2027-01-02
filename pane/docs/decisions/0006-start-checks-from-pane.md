# 0006. Start a check from pane, on our own runner

- Status: Accepted (landed in PR 2109); amended 2026-12-27 (needs Jim's approval on its PR)
- Decided by: Jim (that pane starts checks, on our Cloudflare runner), with the details proposed here
- Date: 2026-12-24
- Asked by: Jim
- Builds on: [pane 0001](0001-internal-sign-in.md) (Access in front of pane), [pane 0003](0003-traffic-lights-and-read-only-api.md) (its "Revisit": a change made through pane is a new decision), [operate 0003](../../../operate/docs/decisions/0003-job-engine.md) (the job engine), [the off-Actions plan](../../../operate/docs/plans/2026-12-off-github-actions.md)
- Requirement: [PANE-019](../requirements.md#pane-019-a-check-can-be-started-from-pane)

## Context

Jim, 2026-12-24:

> I think a feature to start the runs from within pane would be awesome.
> As we move these checks off of github, we could probably have pane send
> a request to start them on our cloudflare runner no?

Yes. The two halves exist and don't talk to each other yet. Checks that
moved off GitHub run on two private Workers: the job engine (Rust jobs that
only call HTTP APIs) and the job runner (one Linux step in a Container).
Both start on a cron, so a check that failed, or whose cause was just
fixed, stays as it is until the next day. Pane shows their reports and can
only wait.

## Decision

1. **A Run now button sits beside each report pane shows from a job.** It
   starts the same code the cron runs, waits for the new report and shows
   it. First: **Free tiers** and **Vendor billing** on the Money page.
2. **Pane asks over a private service binding.** The browser sends
   `POST /api/jobs/<job>/run` to pane's Worker, which sends
   `POST /run/<job>` to the job engine. The engine still has no public
   address, and no token is added: a Worker reaches it only through a
   binding declared in a reviewed PR.
3. **Only a signed-in person can start one.** Pane checks Cloudflare
   Access on every request and refuses a service token here, so an agent
   can't. The request must be JSON, which another site's form can't send.
   `/api/v1` stays read-only (pane 0003).
4. **Only checks that change nothing can be started.** The engine keeps the
   list in code (`STARTABLE`), and pane starts only jobs whose report it
   shows. `retire-resources` deletes old deployments, so it is not on the
   list. A job that writes or deletes needs a new decision with its own
   approval.
5. **At most once a minute for each job.** The engine looks at when the
   last report was written and refuses a sooner run, saying how long to
   wait. A run counts as done only when a new report is stored, so a job
   that fails to write one says so.
6. **A check gets its button when it moves (amended 2026-12-27, see
   [Amendment](#amendment-2026-12-27-the-lights-and-checks-still-on-github)).** A check still on GitHub has
   none: starting it would need a token that can write to Actions, and
   would tie pane to GitHub again (AGENTS.md: "GitHub is only a forge").
   Moving the check is the way to get the button.

```mermaid
flowchart LR
  accTitle: How a check is started from pane
  accDescr: A signed-in person's button press goes through pane's Worker to the private job engine, which runs the check and writes its report to R2, where pane reads it. Linux checks will go through the job runner the same way.
  person["Run now button"]
  pane["pane Worker"]
  engine["Job engine"]
  runner["Job runner Container"]
  reports["Reports in R2"]
  person -->|"Access sign-in"| pane
  pane -->|"service binding"| engine
  pane -.->|"later: Linux checks"| runner
  engine -->|"writes"| reports
  runner -.->|"later"| reports
  reports -->|"reads"| pane
```

## What comes next

| Checks | Where they run now | What gives them a button |
| --- | --- | --- |
| Free tiers, vendor billing | Job engine; since 2026-12-29 also one light, whose button starts both | This PR |
| Security advisories, workflow scan, infra drift | Job engine, job runner | The 2026-12-27 amendment |
| Licenses | Job runner, since 2026-12-29 | Its move |
| Public surfaces | Job engine, since 2026-12-29 | Its move |
| Old Pages deployments | Job engine, since 2026-12-29 | Nothing: it deletes, so it has a light and no button (decision point 4) |
| Security scans | Secrets in history and private vulnerability reporting: job runner; live sites: job engine; the resource sweep: GitHub | [Its move](../../../operate/issues/jobs-security-scans.md) |
| Pull request checks, weekly CI, coverage | GitHub | The [Containers CI seat](../../../forge/issues/private-github-containers-seat.md), which Jim chose to keep off until there is cash flow (2026-12-23) |

## Amendment 2026-12-27: the lights, and checks still on GitHub

Jim, 2026-12-27, about red lights that waited for Sunday's scheduled runs:

> If waiting until sunday is the concern, we should add a button to
> restart the run now into pane

1. **Every light one of our own jobs gives has Run now**, except a job that
   deletes, on the Health page: advisories (job engine), workflows, infra drift and, since 2026-12-29, licenses,
   and since 2026-12-30 secrets in history (job runner), free tiers and public surfaces (job engine).
2. **The job runner answers at once.** Its checks take minutes, so
   `POST /start/<job>` keeps the ask in a Durable Object whose alarm runs
   the check, and `GET /start/<job>` says whether it is still going (option
   D). The page asks every 5 seconds, then reads the lights again.
3. **Three times a day for each runner check,** because Container time past
   the included allowance costs money. One runs at a time, and a cron and a
   run by hand wait for each other instead of failing. The daily workflow
   audit starts this same way, outside the three, so a broken start turns a
   light red before anybody presses the button.
4. **A check still on GitHub gets a link, Run on GitHub,** to the page where
   a person presses Run workflow as themselves, with one sentence on what
   the run does (`by_hand` in `standards/repo-health.toml`). Pane still holds
   no permission to start anything on GitHub (option B stays refused), and
   the link goes when the check moves. A row without `by_hand` has no link:
   Infra apply and Infra mint, for example, change live settings.

## Options

| Option | Money now | Why not |
| --- | --- | --- |
| **A. Pane asks our job engine over a binding (chosen)** | $0 | Only covers checks that have moved |
| B. Pane starts GitHub workflows too | $0 | Needs a GitHub App with Actions write, a new standing credential, for checks we are moving away |
| C. A public endpoint on the engine with a token | $0 | A public address and a stored secret, for no gain |
| D. Put a request on a queue and poll for the result | $0 | More parts. These jobs finish within a minute, so the button can wait. Linux checks that take minutes will need it |

## Cost at scale

A run by hand costs what one cron run costs: a few Worker requests, up to
about 60 calls to Cloudflare's API and one R2 write, or for a runner check
half a minute (workflows) to six minutes (infra drift) of Container time.

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (7 buttons, a few taps a day) | $0; at most about $2 if all four runner checks are started 3 times every day and each runs to its time limit | Container memory, 25 GiB-hours a month included, about 13 used | This PR |
| 5x (25 buttons, 10 on the runner) | $0; at most about $5 at every daily limit | The same | None |
| 100x (500 buttons, 200 on the runner) | $0 for the job engine, up to about $100 at every daily limit | The runner's one run at a time, long before the money | One daily limit for all runner checks together |

## Downsides

- The page waits while the job runs. Closing it early may stop the run, and
  the old report then stays.
- Two people tapping at the same moment can both start a run. Both only
  read, and the later report wins.
- Pane's deploy now needs the job engine's Worker to exist. It does.

## Revisit

- When a check that takes minutes gets a button: answer at once and show
  progress (option D).
- If agents need to start checks: that needs a way in for them, with limits.
