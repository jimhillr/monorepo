# Two forges, no primary

- Status: accepted, 2026-11-29 (Jim, 19:14 UTC: "Adopt it as written")
- Asked by: Jim, 2026-11-29 18:45 UTC: "I do not want either to be a primary. They should be able to run completely independently, in parallel and stay synced. This is critical for reliable uptime. All scheduled processes should be able to be run on either or pulled out into a separate process/service. Shas also have to be the exact same on both sides as we will use commit shas as a tagging mechanism for artifacts and deploys."
- Replaces: the design in [2026-11-github-parallel-forge.md](2026-11-github-parallel-forge.md) (MR !80), and the sync job in MR !82, where one forge's merge waited on the other's main.
- Interim, until this lands (Jim, 2026-11-29 18:47): GitLab stays the only place main changes and push-mirrors it to GitHub, so SHAs already match. Agents push each branch to both forges (GitLab with `ci.skip`) and open a draft GitHub PR, so Actions does CI for free (MR !83). The merger accepts that green GitHub check on the MR's head commit.
- Builds on: [decision 0001](../decisions/0001-provider-agnostic-processes.md) (provider-agnostic processes), [decision 0005](../decisions/0005-machine-identities.md) (machine identities), the merger (`forge/merger`), the broker (`secrets/broker`).

## Requirements

| # | Requirement |
| --- | --- |
| R1 | Neither forge is primary. Either one can be down for hours and work continues on the other: review, CI, merges, deploys and schedules. |
| R2 | `main` has the exact same commits, with the exact same SHAs, on both forges. A SHA tags artifacts and deploys, so one commit has one SHA everywhere. |
| R3 | Every scheduled process can run on either forge's CI, or be moved out to a separate service, with no code change. |
| R4 | A PR opened on either forge can be reviewed, checked and landed. |
| R5 | Cloudflare first, IaC first, free tiers, no secrets in git or state. |

## The core idea

A merge is computed once, by one serialized gate, as a **deterministic commit**, and the same commit object is pushed to both forges.

- Git SHAs come from content: the tree, the parent, the author and committer (names, emails and timestamps) and the message. If the gate fixes every one of those before it builds the commit, any runner that builds it gets the same SHA. The timestamps are the approval time the gate recorded, not the clock of whatever runner happens to do the work.
- A forge's own merge button can never be used, because each forge stamps its own committer and time and would make a different SHA. Both forges protect `main` so that only the gate identity (`jimhillr-gate`) can push to it, and only by fast-forward.
- One serializer decides the order of merges, so the two forges can never get two different commits on top of the same parent.

```mermaid
flowchart LR
  subgraph CF[Cloudflare, free plan]
    Q[Gate coordinator Worker<br/>cron every minute]
    L[(Durable Object<br/>queue, lease, main ledger,<br/>forge health)]
    Q <--> L
  end
  subgraph GH[GitHub]
    GPR[PRs and reviews]
    GA[Actions runners]
    GM[main]
  end
  subgraph GL[GitLab]
    LMR[MRs and approvals]
    LC[CI runners]
    LM[main]
  end
  Q -- reads approvals and checks --> GPR
  Q -- reads approvals and checks --> LMR
  Q -- dispatches the gate job<br/>to a healthy forge --> GA
  Q -. or, when GitHub is down .-> LC
  GA -- same commit, fast-forward --> GM
  GA -- same commit, fast-forward --> LM
  LC -. same commit .-> GM
  LC -. same commit .-> LM
  GA -- reports new SHA --> Q
```

### Why not do it all inside the Worker

Workers Free gives 10 ms of CPU per invocation. Building a squash commit for this repository means fetching and diffing packs, which takes seconds. GitHub's Git Data API could build the commit server-side with exact dates, but GitLab has no API to write a raw commit object, so the GitLab half still needs a real `git push`. That would also make GitHub a dependency of every merge, which breaks R1. So the Worker only decides, and a short **gate job** on any runner does the git work.

## Pieces

### 1. The gate coordinator (Cloudflare Worker plus one Durable Object)

This grows out of today's merger (`forge/merger`). The Durable Object is the one serializer, and it holds:

- **The main ledger:** the canonical `main` SHA, plus which forges have it. This is the source of truth for "what is main".
- **The merge lease:** one merge at a time, with a timeout. A gate job holds the lease while it runs.
- **The queue:** approved changes, in approval order.
- **Forge health:** the last successful API call and push to each forge. A forge is "down" after 3 failures over 5 minutes, and "up" after one success.

Every minute the cron reads the open PRs and MRs on each forge that is up. It records approvals and check results by **head SHA**, and dispatches the next gate job to a runner on a healthy forge: GitHub Actions `workflow_dispatch` first (free), and GitLab's pipeline trigger API when GitHub is down. The runner order is a setting, not code. A third runner (Jim's computer, then Forgejo on Flux) is just another entry.

### 2. The gate job (`chores gate land`, runs on any runner)

It is the same Rust CLI command on every runner, prebuilt once and not rebuilt per run. The steps:

1. Take the lease from the coordinator, which hands over the PR's head SHA, the approval record, the canonical main SHA and the exact commit metadata: author, committer `jimhillr-gate`, both timestamps, and the message with its trailers.
2. Fetch the head commit from whichever forge has it, and fetch canonical main.
3. Squash: the tree of (canonical main merged with the head), with parent = canonical main and the fixed metadata. If the merge conflicts, report back and release, and the coordinator asks the author to rebase.
4. Push the commit to every forge that is up, as `main`, without force. A forge whose main isn't canonical main gets the missing commits first (catch-up), which are also fast-forwards.
5. Report the new SHA and which forges took it. The coordinator advances the ledger.

The gate's credentials (the GitHub gate App key and the GitLab `jimhillr-gate` push token) live only in a protected environment on each forge: the GitHub environment `gate`, limited to the gate workflow on `main`, and a GitLab protected environment. Changing them needs Jim's second approval (decision 0010). SEC-007 gets one exception, for this job alone.

### 3. Catch-up when a forge comes back

While a forge is down, merges continue on the other one. The ledger records that the down forge is behind. When it is up again, the next gate job, or a catch-up job the coordinator sends on its own, pushes the missing commits to it as one fast-forward. Nothing else can write `main` there, so the fast-forward always applies. Branches and PRs that were only pushed to one forge during the outage get pushed to the other by the same job.

### 4. PRs and MRs on either forge

- Agents push each branch to both forges at the same commit (`chores creds push`) and open the PR on both (`chores creds pr` on GitHub, the MR on GitLab). A person who opens one on only one forge gets the twin made by the coordinator.
- **Approval counts by head SHA, on either forge.** Jim approving the GitHub PR or the GitLab MR is the same approval, because both point at the same commit. The coordinator maps each person's identities (`jimhillr` on GitHub, `jim.hill.r` on GitLab). Agents and `jimhillr-reviewer` never count for `human-review`, as today.
- **Checks count by head SHA, on either forge.** A green `Pull Request CI` on GitHub, or a green GitLab pipeline, for the same commit is enough. GitLab pipelines are skipped by default (`ci.skip`), and the coordinator starts one only when GitHub Actions is down, so GitLab minutes are spent only during GitHub outages.
- After landing, the coordinator closes the PR and the MR with a comment naming the main SHA, and labels both `landed`, because neither forge marks a squash it didn't make as merged.

### 5. Deploys and artifacts, keyed by SHA

A push to `main` arrives on both forges, so both would start the deploy workflow. Instead, deploys are claimed: the deploy job asks the coordinator for a lease on `(project, SHA)`, and only the first claim runs. The other forge's job exits green with "deployed by the other forge". Artifacts are stored under their SHA (R2 or Pages), so either forge's build of a SHA is the same artifact name, and a second build is skipped. If the forge that claimed the lease dies mid-deploy, the lease times out and the other forge's job, or the next schedule, takes it over.

### 6. Scheduled processes on either runner, or none

Each scheduled workflow (13 today: nightly CI, CD, coverage, downloads, CodeQL, dependency audit, free-tier usage, infra drift and others) becomes a `chores` command with no forge-specific steps (decision 0001). Its schedule moves from each forge's own cron into the coordinator's schedule table. At the due time the coordinator takes a lease on `(job, time slot)` and dispatches it to the first healthy runner. Moving a job out to a separate service (a Worker, or a container on Flux later) just means pointing its entry at that service. The forges' own cron triggers are removed, so a job never runs twice.

Data branches (`evals-results`, `coverage-results`, `feedback-data`, `evals-triage`) are pushed by their jobs to both forges, as the gate pushes main. Moving that data to R2 later would be simpler still.

## Failures and split brain

| Case | What happens |
| --- | --- |
| GitHub down | The coordinator dispatches gate jobs to GitLab CI and starts GitLab pipelines for checks. Merges continue. GitHub catches up when it's back. |
| GitLab down | The same, mirrored. It's the normal path anyway, since jobs run on Actions first. |
| Both down | Nothing merges. Work continues locally and on branches. |
| Cloudflare down | Nothing merges, because there is no serializer. Reviews, CI and branch pushes continue on both forges. It fails closed: merges pause instead of diverging. |
| Gate job dies mid-push | The lease times out. The ledger still shows the old main. The pushed commit, if any reached a forge, is the same deterministic commit, so the next job sees that forge already has it and finishes the other one. |
| Two jobs race | Impossible while the lease holds. If a stale job pushes after its lease expired, it's still a no-force fast-forward of the same deterministic commit, or it's rejected. |
| Someone writes main by hand, or uses a forge's merge button | Branch protection rejects it: only the gate identity may push. If it happens anyway (an admin bypass), the coordinator sees that a forge's main isn't on the ledger, stops all merges and asks Jim. It never force-pushes. |
| A forge's main is ahead of the ledger with a gate commit | The job reported too late. The coordinator adopts it when it matches the deterministic commit for the leased change. Otherwise it stops and asks. |

## Cost

All of it fits the free tiers. Build effort counts against the $25 a month Claude Code budget.

| | Now (~30 merges a day) | 5x (~150 a day) | 100x (~3,000 a day) |
| --- | --- | --- | --- |
| Workers requests (cron 1,440 a day plus API calls) | ~5,000 a day of 100,000 | ~12,000 | ~80,000: near the limit, so batch reads |
| Durable Object requests | ~3,000 a day | ~10,000 | ~70,000 |
| GitHub Actions gate jobs (~1.5 min each, free on a public repo) | ~45 min a day | ~225 | ~4,500. That's more than one queue can do serially (1,440 minutes in a day), so land in batches: one job lands up to 10 approved changes, each its own commit. |
| GitLab CI minutes | 0, except during GitHub outages | 0 | 0 |
| Money | $0 | $0 | $0 |

Build effort is about 4 to 6 thread days in phases, each its own MR.

## Phases

| # | What | Needs |
| --- | --- | --- |
| 1 | Interim (in flight): GitLab merges and mirrors, Actions does CI, agents open draft GitHub PRs (MR !83, the merge queue thread's GitHub-check change) | Jim fixes the network secret's host |
| 2 | The coordinator Durable Object: ledger, lease, queue, health. It runs in dry run beside today's merger and logs what it would do | Nothing from Jim |
| 3 | `chores gate land`: the deterministic squash and push to both forges. A test checks that two runners give the same SHA | Phase 2 |
| 4 | Switch over: turn off GitLab's push mirror, protect main on both forges for the gate identity only (GitHub `Gate` ruleset, GitLab protected branch, both in `infra`), put the gate credentials in the protected environments | Jim: the infra run approval, and one card for the GitLab gate token |
| 5 | Deploy leases by SHA | Phase 4 |
| 6 | Schedules move to the coordinator, and the forges' own crons go | Phase 4 |
| 7 | Third runner, then Forgejo on Flux as a third forge: one more entry in each table | Later |

## Downsides

- Cloudflare becomes the one thing merges can't do without. That's a deliberate trade: one serializer is what keeps the SHAs the same. Merges pause during a Cloudflare outage and nothing diverges.
- The gate identity can write main on both forges, so its credentials are the most sensitive in the system. They are scoped to protected environments, rotated on a schedule and changed only with Jim's second approval.
- Neither forge shows a PR as "merged". Closed with a `landed` label and the SHA is the replacement, and pane's Acknowledge page reads the ledger.
- Every scheduled job has to be forge-neutral before it can move. Some workflows use GitHub-only actions today (CodeQL in particular), and those stay GitHub-only and say so.

## Alternatives considered

- **Each forge merges its own PRs, and a sync job copies across** (MR !82). One forge's merge would have to wait for the other's main, or the mains diverge. That fails R1.
- **One primary with a standby** (the card withdrawn on 2026-11-29). Jim rejected having a primary.
- **The forges' merge buttons, then reconcile.** They give different SHAs, which fails R2.
- **Cloudflare Artifacts as a neutral third repository.** It's Git-compatible storage reachable from Workers. It adds a third copy and doesn't remove the need for a runner to compute merges. Worth a look again once Forgejo is on the table.
- **A serializer that uses both forges' refs as the lock.** Two jobs could each win on a different forge and diverge. Git has no cross-host compare-and-swap, so it needs one serializer.
