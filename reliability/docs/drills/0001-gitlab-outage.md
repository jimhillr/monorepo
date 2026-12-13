# Drill 0001: lose GitLab, land and deploy through GitHub alone

- Status: Designed, not yet run. Implementation is
  [gitlab-outage-drill-switch](../issues/gitlab-outage-drill-switch.md).
- Asked for by Jim, 2026-12-01: "design a chaos test that causes network
  traffic to gitlab and between gitlab and GitHub to be blocked and see if
  we can still build and deploy code".
- Owner: reliability (drills, [decision 0001](../decisions/0001-reliability-domain.md),
  REL-208), run under operate's incident process
  ([operate decision 0001](../../../operate/docs/decisions/0001-incident-process.md):
  "A quarterly drill rehearses one failure ... so the runbook is tested
  before it is needed").
- Builds on [forge decision 0007](../../../forge/docs/decisions/0007-gate-pushes-to-both-forges.md)
  and the [merger README](../../../forge/merger/README.md) (forge health,
  catch-up leases).

## Question it answers

Forge decision 0007 says "If GitHub is down. Our gitlab flows need to still
work and vice versa." Nothing has tested the GitLab half. The drill makes
GitLab unreachable from everything we run, then checks that one change is
still reviewed, built, landed on main and deployed through GitHub alone, and
that GitLab is caught up to the identical SHA once the block lifts.

## What gets blocked

The GitLab push mirror to GitHub is gone (Jim deleted it 2026-12-05, see the
[incident](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md)),
so the only traffic between the forges is the gate's.

| Path | How the drill blocks it |
| --- | --- |
| Gate coordinator (merger Worker) to gitlab.com: API reads, ref advertisement, `git-receive-pack` push, catch-up fetches | `CHAOS_BLOCK` in the Worker (below) |
| Any GitHub Actions job or `chores` command that calls GitLab | Repository variable `JIMHILLR_CHAOS_BLOCK`; a shared setup step maps gitlab.com to 0.0.0.0 while it names `gitlab` |
| Agent sessions to gitlab.com | The drill thread pushes to GitHub only and treats a GitLab error as expected |
| GitLab CI | Not blockable by us, but nothing is pushed there, so it runs nothing |

This simulates "GitLab unreachable from us". We can't stop GitLab's own
servers, so it doesn't cover GitLab half-up (slow or wrong answers); that is
a later drill.

## Injecting the fault safely and reversibly

1. **One switch with an expiry.** Worker variable
   `CHAOS_BLOCK = "gitlab until 2026-12-NNTHH:MMZ"`. Every outbound fetch in
   the merger (today `Fetch::Request` in `coord_glue.rs`, `github_glue.rs`,
   `land_glue.rs` and `lib.rs`, so first one shared helper) refuses a request
   to a listed host with the error a network failure gives. Forge health then
   marks GitLab down after 3 failed reads in 5 minutes, as for a real outage.
   Past the expiry, or if the value doesn't parse, the switch is off: a
   forgotten switch heals itself and a typo fails open.
2. **Set in the dashboard, not by a merge.** Landing is what is under test,
   so turning the fault on or off must not need a landing. Jim edits the
   variable under Worker > Settings > Variables. `wrangler.toml` ships
   `CHAOS_BLOCK = ""`, so the next deploy clears it too, and
   `standards/settings.toml` lists it.
3. **Actions switch**: the repository variable, same format and expiry,
   checked by the setup step.

No new vendor, no secret, no state.

## Blast radius

- **One canary change**: a docs-only PR adding this drill's run log,
  `reliability/docs/drills/runs/<date>-gitlab.md`. It is the only change
  that lands in the window: no product code, credentials or infra.
- **Empty queue first**, so no real change waits on the drill, and other
  threads don't push during it.
- **Time box: 90 minutes** of block (the expiry), inside class B's 4-hour
  recovery target ([uptime.md](../uptime.md)).
- **Deploys**: the canary deploys nothing. Deploy health is shown by one
  manual Push Main redeploy of a class C site at the drill's SHA.
- **End users**: nothing they see changes, so no risk to them.
- **One commander thread** runs the drill and is the only one asking Jim
  anything about it.

## Preconditions (checked the day of)

1. The coordinator's queue is empty and both mains read the same SHA.
2. The jimhillr-gate App is still on GitHub main's ruleset bypass (it is as
   of 2026-12-05); without it GitHub refuses the gate's push.
3. The last landing's Push Main run and the coordinator are green.
4. No open incident on any forge or on Cloudflare.
5. Both Claude windows have headroom for one thread for about an hour.

## Steps

| # | Who | Step | Check |
| --- | --- | --- | --- |
| 1 | Commander | Start the run log; record both mains | Equal |
| 2 | Jim | Set `CHAOS_BLOCK` (90 min) and the Actions variable | Merger log shows refused GitLab fetches |
| 3 | Commander | Wait up to 5 minutes | Coordinator reports GitLab down where Jim sees it (pane Health or the gate status) |
| 4 | Commander | Push the canary to GitHub only, open the draft PR, mark it ready | GitHub Actions green; no step reaches GitLab |
| 5 | Jim | Approve the PR on GitHub (auto-merge stays off) | Coordinator queues it from GitHub alone |
| 6 | Coordinator | Lands on GitHub only | GitHub main moves, with trailers; ledger shows GitLab behind |
| 7 | GitHub Actions | Push Main on the new SHA | Green |
| 8 | Commander | Manual redeploy of one class C site at that SHA | Its `/version.json` names the drill SHA |
| 9 | Jim | Clear both switches | |
| 10 | Coordinator | GitLab up after one good read; catch-up lease fast-forwards it | Both mains equal, same SHA |
| 11 | Commander | Close the run log with timings; file each miss as a `FIX` | |

## Success criteria

All of these, or each miss becomes a `FIX` issue:

1. With GitLab blocked, a GitHub-only PR was approved and landed on GitHub
   main by the coordinator with its trailers, with no human workaround.
2. CI ran and passed on GitHub Actions alone.
3. Push Main and the redeploy succeeded; the live `/version.json` names the
   drill SHA.
4. GitLab was shown as down to Jim within 5 minutes (the 2026-12-05
   incident's gate stopped and told no one).
5. After the block lifted, GitLab main reached the same SHA by fast-forward
   within 15 minutes: no force push, no divergence stop.
6. Zero GitLab CI minutes used in the window.
7. Approval to landed under 15 minutes; whole drill under 2 hours.
8. Nothing else landed and no other site changed.

## Abort and roll back

Abort on any of: a real incident on a forge or Cloudflare, the coordinator
reporting `diverged`, any landing other than the canary, a deploy touching
anything but the chosen site, or 90 minutes passing.

1. Jim clears `CHAOS_BLOCK` (or lets it expire) and the Actions variable.
2. If the canary landed on GitHub only and catch-up fails, re-run the
   catch-up lease; if GitLab still refuses, follow
   [break-glass: one forge down](../runbooks/break-glass-one-forge-down.md)
   (Gate Land was removed, forge decision 0007 amendment). Never
   force-push either main.
3. If the canary is open and unlanded, close it.
4. If a main diverged, stop all landings and open a real incident; the run
   log becomes its timeline.
5. Before closing, confirm both mains equal and the queue healthy.

## Later drills

Lose GitHub and land through GitLab (costs GitLab CI minutes, so right after
a monthly reset), lose Cloudflare (landings pause; break-glass runbooks), and a revoked
gate token.

## Cost

Money: $0 now, at 5x and at 100x (a Worker variable, a repository variable
and one Actions setup step on free tiers). GitLab CI minutes: zero by design.
Claude: one small implementation PR and one commander thread of about an
hour per run, quarterly.
