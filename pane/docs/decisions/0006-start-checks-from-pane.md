# 0006. Start a check from pane, on our own runner

- Status: Proposed (Jim asked for it; the record needs his approval on the PR)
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
6. **A check gets its button when it moves.** A check still on GitHub has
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
| Free tiers, vendor billing | Job engine | This PR |
| Security advisories | Job engine, no report in pane yet | [Buttons on the Health page](../../issues/run-now-on-health-page.md), after its light reads the job |
| Public surfaces | Built in the engine, switched off | [Its move](../../../operate/issues/jobs-public-surfaces.md) |
| Security scans, infra drift, workflow scan | GitHub, or the runner's own cron | [Start Linux checks from pane](../../issues/run-now-linux-checks.md) |
| Pull request checks, weekly CI, coverage | GitHub | The [Containers CI seat](../../../forge/issues/private-github-containers-seat.md), which Jim chose to keep off until there is cash flow (2026-12-23) |

## Options

| Option | Money now | Why not |
| --- | --- | --- |
| **A. Pane asks our job engine over a binding (chosen)** | $0 | Only covers checks that have moved |
| B. Pane starts GitHub workflows too | $0 | Needs a GitHub App with Actions write, a new standing credential, for checks we are moving away |
| C. A public endpoint on the engine with a token | $0 | A public address and a stored secret, for no gain |
| D. Put a request on a queue and poll for the result | $0 | More parts. These jobs finish within a minute, so the button can wait. Linux checks that take minutes will need it |

## Cost at scale

A run by hand costs what one cron run costs: a few Worker requests, up to
about 60 calls to Cloudflare's API and one R2 write.

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (2 buttons, a few taps a day) | $0 | Cloudflare's API limit of 1,200 calls in 5 minutes: one run a minute stays under it | This PR |
| 5x (10 buttons) | $0 | The same, if every button is tapped every minute | None |
| 100x (200 buttons) | $0 for the job engine | Container minutes, once Linux checks have buttons: 375 vCPU-minutes a month are included | A daily limit for each Linux check |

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
