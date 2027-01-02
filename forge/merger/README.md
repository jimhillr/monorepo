# forge/merger

The merge step of the forge gate on GitLab (phase 2 of
[gate merges on approval](../docs/plans/2026-11-gate-merges-on-approval.md)).
Jim only taps **Approve**. This Worker, `jimhillr-forge-merger`, does the rest
every 2 minutes:

1. Rebases the next approved MR that is behind main (GitLab is fast-forward only): MRs labelled `merge-next` first, then oldest first. An MR GitLab cannot rebase (conflicts, or "Rebase failed") is skipped, flagged once with a note, and the queue moves on. Each run reads only approved, non-draft MRs, asks GitLab to recheck "unchecked" statuses, and keeps part of its call budget for the rebase.
2. Plays (or retries) the MR's `jimhillr-gate` job once a human has approved
   since the gate last ran, the checks are green and the gate's rules
   already pass (below), so the job runs only when it will pass.
3. Merges with `sha=<head>` and `squash=true` once GitLab says the MR is
   mergeable and the gate passed on that exact commit. The squash commit's
   body carries the audit record as trailers (forge decision 0001 point 7):
   the MR link, each standing human approval with its time, the gate's
   verdict with the roles it counted, the gate job, and the branch commits'
   `Co-authored-by:` lines. With no human approval to record, it doesn't merge.

Who may approve is the gate's rules, [`forge/ci/gate`](../ci/gate/README.md)
(a path dependency, built without its CLI) with `standards/reviewers.toml`
read from main once per run. The Worker checks them itself for every
approved MR with green checks, at 3 reads an MR: the MR's versions, the
head version's diff and the project's members. Machine accounts never hold
human roles; on GitHub, only the narrow `[auto_reviewer]` entry in
`standards/reviewers.toml` (`jimhillr-reviewer-app[bot]`, forge decision 0008)
may satisfy eligible auto-review PRs (product-plane agent change PRs, or safe
patch/minor Dependabot bumps outside protected domains and pinned dependencies),
recorded in `Approved-by:`. The `Gate:` trailer is that verdict.

While the frozen bootstrap still has the `jimhillr-gate` CI job, the job
must pass too. Once a bootstrap paste removes it
([issue](../docs/issues/forge-merger-runs-rust-gate.md)), the rules are the
gate and the trailer reads `Gate-run: forge merger on <sha>`; the code
already handles a pipeline with no gate job.

A change to `forge/ci/gate` changes the merger, so it ships only when the
merger deploys again.

## GitHub Actions as GitLab's CI (interim)

While GitLab CI minutes are short (Jim, 2026-11-29), agents push each branch
to both forges at the same commit, with `-o ci.skip` on GitLab, and open a
draft GitHub PR (`chores creds push`, `chores creds pr`). The merger then
counts green GitHub check runs on the MR's head, or on an earlier head with
the same patch id, as the MR's checks. An MR with no GitLab pipeline has no
CI gate job, so the gate's rules in this Worker are the gate, and its
rebases use `skip_ci`. It signs in with the App in `GITHUB_CI_APP_ID` (the
gate App, read only here); empty turns it off. Remove this once GitHub lands
its own PRs.

## GitHub pull requests through GitLab (interim)

Jim, 2026-11-29: "Lets use gitlab MRs only until our minutes run out then
move over to GitHub from there." GitLab stays the only writer of main and
mirrors it to GitHub, so both forges keep the same SHAs. To land a change
with no GitLab pipeline:

1. Push the branch to GitLab with `-o ci.skip` and to GitHub, at the same
   commit, and open only the GitHub pull request. GitHub Actions runs CI.
2. Jim approves on GitHub.
3. Every five minutes (the minute cron at :02, :07 and so on,
   `src/bridge.rs`), the merger reads 3 open pull requests in turn. For
   one with a human approval on its head, green checks including
   `CI result` (a change of documents only gets no CI and needs none,
   [decision 0024](../docs/decisions/0024-no-ci-for-docs-only-changes.md)), and passing gate rules (`standards/reviewers.toml`), it
   takes one step: open a draft GitLab MR for the branch, labelled
   `github-pr` (a draft starts no pipeline); take it out of draft; rebase
   it with `skip_ci` when main moved; squash-merge it, with the GitHub
   approval in `Approved-by:` and both links in `Merge-request:`; then
   comment on the pull request with the landed commit and close it.

It waits, and logs why, when the branch is missing on GitLab or at another
commit, when someone else's GitLab MR is open for the branch, or on a
conflict. The GitLab merge queue ignores these MRs, because nobody approves
them on GitLab. The GitHub token it asks for adds `pull_requests` write
(the App already has it), only to comment on and close the pull request. Phase 3
(`chores land`) replaces the GitLab steps with a coordinator lease.

## The gate coordinator (dry run)

Phase 2 of [two forges, no primary](../docs/plans/2026-11-two-forges-no-primary.md):
the one serializer for merges on both forges. [`src/coord.rs`](src/coord.rs)
is the state, pure and tested; [`src/coord_glue.rs`](src/coord_glue.rs) keeps
it in one SQLite-backed Durable Object, `Coordinator`, and feeds it.

- **Main ledger:** canonical main, the mains it replaced, and each forge's
  main when last read. A forge whose main is an older canonical main is
  behind and gets a catch-up lease. A main the ledger never landed stops
  all merges until a person looks, except in follow mode (below).
- **Lease:** one gate job at a time, 15 minutes at most.
- **Queue:** changes keyed by head SHA, so a commit's GitHub PR and GitLab
  MR are one change. It is ready when one forge's gate rules pass on that
  forge's approvals and one forge's checks passed on that commit. Ready
  changes land in the order they became ready, except front changes
  (below).
- **Checks** ([`checks.rs`](../ci/gate/src/checks.rs)): the latest run of
  each check counts. A cancelled check stops counting only once the same
  check, or the jobs its unread matrix (`ci / ci (${{ matrix.project }})`)
  expands to, passes in a run that finished later. Until then it blocks, as
  any failure does.
- **Front of the line** ([`src/front.rs`](src/front.rs), the
  [roadmap's](../docs/plans/2026-12-merge-gate-roadmap.md) "Front of the
  line"): Jim adds the `merge-next` label to a pull request (or MR) and,
  once it is ready, it lands ahead of every other waiting change; among
  several, the earliest label first. A labelled change is read on every
  GitHub poll, plus one read of its label events to see who added it. The
  label counts only when a human named in a grant in
  `standards/reviewers.toml` added it (Jim today; not the catch-all
  `collaborators`, never a machine). Anyone else's label is ignored and
  the change is told so in one comment. It never skips approval, checks
  or the gate's rules and never interrupts a lease that is out. The
  landing commit records it as `Gate-priority: front, <login>, <when>`.
- **Pulled back** ([`src/withdrawn.rs`](src/withdrawn.rs)): moving a pull
  request or MR to draft wins over an approval the gate already read, as do
  closing it, pushing to it and, on GitLab, taking the approval back. Each
  forge read drops such a change from the line, and right before a landing
  moves the first main, every forge whose approval it rests on
  (`approved_on` in the lease) is asked once more. If the change was pulled
  back, no main moves, its turn ends and the next change lands. If the forge
  can't say, the landing is tried again after a wait, as any landing that
  couldn't finish. Ready again with the same commit, it lands on its
  standing approval. The time left between that look and main moving is
  the few seconds GitHub needs to take in the moved branch.
- **Stacks** ([`src/stack.rs`](src/stack.rs),
  [decision 0011](../docs/decisions/0011-stacked-pull-requests.md)): every
  forge read records each open change's head and reference. A change whose
  history (fetched to land it anyway) holds another open change's head
  waits for it (`waits_for` in the state), keeps its place, is told once in
  a comment and is never paged as stuck. Once the lower change lands, the
  upper one merges with the lower change's head as its merge base (the
  lease carries the newest 50 landings), so it needs no update, CI run or
  new approval. Jim's `merge-next` label on an upper change lands it with
  the open changes below it inside, and closes those as landed.
- **Forge health:** down after 3 failed reads in 5 minutes, up after one
  success. Gate jobs go to GitHub Actions first, then GitLab CI.

A cron every minute reads one forge, GitLab on even minutes and GitHub on
odd ones (read only, as the gate App in `GITHUB_CI_APP_ID`), and looks
closely at 5 changes a run, in turn. Pull requests the coordinator wants
(approved, checks not yet green) and any updated in the last 10 minutes
(an approval moves `updated_at`) are read first, so a fresh approval is
read within about 2 minutes instead of waiting for the rotation. **Dry run:** today's merger still lands
GitLab MRs and the mirror copies them, so the coordinator follows that main
instead of stopping, never hands out a lease and writes to neither forge.
It logs what it would dispatch. `GET /v1/coordinator` shows its state.

### The gate job's lease and report

`chores land --lease lease.json` (phase 3, chores) takes the lease as JSON
and writes the report as JSON. The gate workflow does the HTTP calls:

- `POST /v1/lease`: 200 with `{"lease": {...}, "github_token": "..."}`, or
  204 when there is nothing for this runner (or `COORD_LIVE` isn't `1`).
  `github_token` is a one-hour jimhillr-gate installation token with
  contents write on this repo, minted per lease, so no GitHub secret sits
  in CI. The GitLab push token is the `gate` environment's
  `GITLAB_GATE_PUSH_TOKEN`.
- `POST /v1/report`: the report below; 409 when it isn't the current
  lease's.

Both need `Authorization: Bearer <OIDC token>` with audience
`jimhillr-gate`, checked against the issuer's keys with WebCrypto
(`src/oidc.rs`), so no shared secret exists. GitHub: repository
`jimhillr/monorepo`, ref `refs/heads/main`, environment `gate`, and
`job_workflow_ref` `.github/workflows/gate-land.yml@refs/heads/main`.
GitLab: project `jim.hill.r/monorepo`, ref `main`, protected. Anything else
gets 401.

When live, the coordinator remembers every head it landed, never queues one
again. A landing queues its PR and MR to close, closed only once every
forge's main has the landing (`State::to_close_now`; a landing one forge
missed waits for the catch-up), and the next even
minute with anything to close spends its run on that instead of the GitLab
read: a note naming the main commit and a close, at most 3 a run.

**Merged, not closed** (`SHOW_MERGED = "1"`, forge decision
[0018](../docs/decisions/0018-gate-landed-changes-show-merged.md)): the
landing on the change's own forge also moves its branch (same
repository only, not a fork) from the approved head to the landing commit:
atomically with main in one git push on GitLab when GitLab is the last
forge to take main. On GitHub the branch moves by a ref call just
*before* GitHub's main, only while it is still the approved head (GitHub's
API has no two-ref update): GitHub marks a pull request merged only when a
push to main brings its head, never when the head moves onto a commit main
already has (2026-12-22: #1916, its branch moved after main, stayed
Closed). The gate waits up to `HEAD_WAIT_READS` reads for the pull request
to show the new head, then moves main; if main doesn't take the commit,
the branch goes back to the approved head. GitHub goes first, so a later
forge that fails leaves GitHub showing the change merged until the
catch-up brings that forge's main along. The forge then finds the head on main and marks the
pull request or MR merged, so it shows as Merged and pane's Acknowledge
page lists it. Main's SHA is the same on both forges as before, and there
is no second CI wait. The closing minute still posts the note, reads the
change first, and skips the close when it is already merged. If GitLab
refuses the two-ref push, main is pushed alone as before, and if GitHub
keeps the branch, it is left; either way the change is closed. Pull Request CI and MR pipelines skip the moved head (on GitHub, every
pull request workflow skips an event the gate's App `jimhillr-gate[bot]`
sent). Design:
[merged, not closed](../docs/research/2026-12-merged-not-closed.md).

**When merges stop**, the same closing minutes comment once on each
approved change the stop holds up, with the reason and where to look, so
the approver hears about it in minutes (2026-12-05: a GitHub auto-merge of
#1130 stopped the gate for over 40 minutes before anyone noticed).

**When one change can't land**, they comment once on it for each commit,
with the reason ([`src/blocked.rs`](src/blocked.rs)). A conflict with main
names the file and asks the author to merge main in and get a fresh
approval; it never counts toward the 30-minute page, because nothing is
broken. A forge that declined main is said once too, and the approval
stands while the gate retries. A landing that couldn't finish says nothing:
it is retried within minutes.

```json
{"lease_id": 1, "kind": "Land", "runner": "github",
 "head_sha": "<40 hex>", "main_sha": "<40 hex>",
 "author_name": "...", "author_email": "...", "author_date": "2026-11-29T19:14:38Z",
 "committer_name": "jimhillr-gate", "committer_email": "jimhillr-gate@jimhillr.com",
 "committer_date": "2026-11-29T19:14:38Z",
 "message": "Title (!7, #12)\n\nMerge-request: ...\nApproved-by: ...\nGate: ...\nGate-priority: ... (front changes only)\nGate-run: ...\n",
 "forges": ["github", "gitlab"], "approved_on": {"github": "#12"},
 "taken_at": 0, "expires_at": 0}
```

`kind` is `Land` (squash `head_sha` onto `main_sha`, push to `forges`) or
`CatchUp` (push `main_sha` to `forges`). Both dates are when the change
became ready, so every runner builds the same commit. The report:

```json
{"lease_id": 1, "new_sha": "<40 hex>", "forges": ["github", "gitlab"], "error": null}
```

with `new_sha` null and `error` `"conflict"` when the change can't be
squashed onto main (the change waits for a new head), or `error`
`"diverged: <forges>"` when a forge's main isn't a fast-forward from the
ledger (all merges stop). A stop from a split report lifts by itself once
every forge reads main at the ledger's commit again, since that split was a
stale read; any other stop waits for a person.

### Webhooks

The `jimhillr-gate` App's webhook (`POST /v1/webhooks/github`) makes the
gate read GitHub the moment something can make a change ready: an
approving review, a green `CI result` check run, a draft marked ready, or
a `merge-next` label (`src/hook.rs`). That pull request is read first, ahead of the rotation (`hook::head_of`): on 2026-12-09 two approvals were read seconds later but left out of a window full of other pull requests the gate wanted to read. The read is the same as the
odd-minute cron's, in the webhook's own invocation (its own 50
subrequests), and the coordinator's alarm then lands what is ready within
seconds, so an approved, green pull request lands in well under a minute
(Jim, 2026-12-08: "It should merge within 60 seconds"). Every delivery is
checked against `X-Hub-Signature-256` with the Worker secret
`GITHUB_WEBHOOK_SECRET` in constant time; a bad signature gets 401, and
without the secret the route answers 404, so the gate simply polls. Other
events get 204. Turning it on is
[a runbook for Jim](../../standards/docs/runbooks/gate-webhook.md).

### Relay feed

Every verified webhook about a `claude/*` branch of this repository (a
`pull_request`, `pull_request_review` or `check_run` event) is also cut down to a small event
(`src/relay_feed.rs`) and sent to the agent relay's `change_event` Workers
RPC method over the `RELAY` service binding (`src/relay_feed_glue.rs`). The
relay keeps each branch's pull request number, head commit, state, checks
and review decisions (who, which state, which commit; never the review's
text) from these, so threads watching their changes with `chores creds change`
no longer read GitHub each time ([forge decision 0014](../docs/decisions/0014-app-only-push-through-broker.md);
the rate limits behind it: [research](../docs/research/2026-12-github-app-rate-limit.md)).
Pull requests from forks and other branches are not sent. The binding points
at `jimhillr-secrets` until the relay moves to `forge/relay`
([forge decision 0015](../docs/decisions/0015-relay-in-forge.md), phase 2).
It runs before the dry-run check, since it writes nothing to a forge, and a
failed forward is only logged.

### Telling the event hub

Each change the gate lands becomes one `forge.change.landed` event on the
[event hub](../../operate/events/README.md) (operate decision
[0004](../../operate/docs/decisions/0004-event-hub.md)), whichever forge
holds it: its number, branch, link and the commit on main, never its title.
Two more fields are for [the deploy service](../../deploy/service/README.md):

- `seq` goes up by one for each commit the gate puts on main, so a reader
  can tell the newer of two landings. The coordinator counts it
  (`State::landings`).
- `changed` lists the files that differ from the main before, or their
  folders when there are too many. The gate compares the two mains' trees
  ([`src/changed.rs`](src/changed.rs)) after the landing and before its
  report, for at most 5 seconds. When it can't read them the list is left
  out, which means anything may have changed.

[`src/outbox.rs`](src/outbox.rs) holds the rules and
[`src/outbox_glue.rs`](src/outbox_glue.rs) calls the hub's `publish` RPC
method over the `EVENTS` service binding.

1. Right before the first push, the landing's commit goes into the
   coordinator's state (`outbox`), not yet on main.
2. Once the ledger's main is that commit, the record is confirmed.
3. The end of the same run publishes it and removes the record.

If the run stops after step 2, or the hub doesn't answer within 5 seconds,
the next run (at most 2 minutes later) publishes it. The event's ID comes
from the commit, so the hub drops a repeat. A hub that is away never fails a
landing; the newest 200 landings wait for it. A change from a fork has no
event, because its branch name is a stranger's text.

A run that stops after a push but before its report used to stop all merges
when its lease ran out, as if someone had written main by hand. Now the gate
finds that main in the record it wrote first, takes it as its own landing,
and catches the other forge up.

What people and checks do on GitHub reaches the hub from the same webhooks
as the [relay feed](#relay-feed) ([`src/forge_events.rs`](src/forge_events.rs)
holds the rules, [`src/forge_events_glue.rs`](src/forge_events_glue.rs) makes
the calls), for `claude/*` branches and never with a title or other typed
text:

| Event | When |
| --- | --- |
| `forge.change.approved` | A collaborator or the reviewer App approves the newest commit of an open pull request. The repository is public, so anyone else's review tells nothing. |
| `forge.change.changes_requested` | One of them asks for changes. |
| `forge.change.closed` | A pull request is closed without landing. |
| `forge.checks.finished` | Every check on the newest commit has finished, `passed` by the gate's own rule for green or `failed`. |

- **Never in a landing's way.** The hub is told beside the webhook's work,
  after its answer if need be, with one try of at most 5 seconds. A failure
  is only logged, so an event can be lost; `chores creds change ask` still
  checks before anyone asks Jim.
- **A landing is told once, by the gate.** A merged pull request publishes
  nothing here. Before any other event the coordinator is asked whether the
  gate landed that commit (`State::gate_landed`: its landed list and
  `outbox`), and if it did, or can't say, nothing is published.
- **Checks cost a few GitHub reads for each push.** Nothing is read before
  the commit's `CI result` finishes. Then all its checks are read once, and
  again only when a slower or re-run check finishes, until all have passed.
  The commits still awaited are kept beside the gate's state, not in it. A
  commit with more than 100 check runs has no event.

### Agents read the gate

Agent sessions can't pass the `forge_merger` Access app, so the gate's
state reaches them another way: the `gate_state` Workers RPC method
(`src/gate_rpc.rs`), which only a Worker bound to this one can call. Secret
management serves it to authorized sessions as `GET /gate[?head=<sha>]`
([secrets/service](../../secrets/service/README.md)), and `chores creds
change status <branch>` prints it as `gate`. Without a head it answers the
whole state, like `GET /v1/coordinator`; with one it answers that head's
queue entry, its place among the changes waiting to land, `landed_as` once
landed, and the ledger main, `stopped`, `git_wait` and `lease`
(`src/gate_view.rs`). One Durable Object read a call; it writes nothing.
`GET /v1/coordinator` stays behind Access.

### Reviewer sweep

The reviewer bot ([`forge/reviewer`](../reviewer/README.md)) runs on
its own webhook and has no cron. So that a missed delivery can't leave a
pull request unreviewed, the 2-minute cron calls the reviewer's `sweep` Workers RPC method every
10 minutes over the
`REVIEWER` service binding (`src/sweep.rs`). The sweep is not a route on
the reviewer, so only a bound Worker can start one, with no shared secret
(Jim, 2026-12-08: "restrict this more cleanly through infrastructure").
The sweep only spends its calls on pull requests auto-review could
approve (not drafts, an eligible author, no blocking label).

### Git LFS files

The gate lands an LFS file's pointer, never its bytes, so before it moves any
main it checks that the LFS store holds the object behind every pointer the
change adds or changes ([forge decision 0021](../docs/decisions/0021-big-files-in-lfs-on-our-own-store.md)
point 7, [`src/lfs.rs`](src/lfs.rs)):

- **Finding the pointers.** From what a landing already reads from GitHub for
  GitLab, or one GitLab fetch of the head's trees and files under 1 KiB that
  main lacks. With GitLab down, GitHub's API for the changed trees and the
  files a pointer's size. A pointer main's history already has, such as a
  file moved to another folder, isn't asked about when GitLab is read.
- **Asking the store.** Its `has_object` RPC method over the `LFS_STORE`
  service binding ([`src/lfs_glue.rs`](src/lfs_glue.rs)), read only, 50 at a
  time. A change with no pointer never asks.
- **An object is missing:** the change is held, and one comment names up to
  20 of the files and tells the author to push them. Other changes land past
  it, and it never pages. Every landing run (at least every 2 minutes) asks
  again, up to 5 held changes a run and with no forge read, and the change
  lands once its objects are there, with no new commit or approval.
- **The store can't be asked** (no binding, no Worker behind it, an error):
  only changes that add LFS files wait, keeping their place, and the
  30-minute page below names the reason.

A held change's `queue_entry` in the gate state has the files and any reason
under `lfs`. The LFS Worker must exist before the merger deploys with the
binding; if it doesn't, Cloudflare most likely refuses the deploy and the
version already live keeps landing
([deploy-order-service-bindings](../../standards/issues/deploy-order-service-bindings.md)).

### GitLab's settings

GitLab refuses a push whose LFS pointers name objects its own LFS store
lacks ("LFS objects are missing"), and ours are in our own store. It skips
that check for a project with Git LFS turned off, so the gate keeps
`lfs_enabled` off on the GitLab project
([`src/gitlab_settings.rs`](src/gitlab_settings.rs), forge decision 0021):

- **Once an hour**, at two minutes past, it reads the project and puts the
  setting back if someone turned it on. A new deploy sets it within the
  hour. A failure is a `gitlab settings:` line in the Worker's log.
- **Before landing a change with LFS files**, it does the same, and if
  GitLab can't be read or written the change is not finished and is tried
  again, with no main moved. GitHub takes main first, so without this a
  refusal by GitLab would split main and every later landing would wait on
  a catch-up GitLab keeps refusing.

### Paging when the gate is broken

When an approved change with green checks has been ready for 30 minutes
(`PAGE_AFTER_MS`) without landing, whatever the cause (a stop, a forge
that can't catch up, leases that keep failing), the coordinator comments
once on its pull request or MR with an @mention of `PAGE_LOGIN` (Jim), the
reason and the break-glass runbook. GitHub Mobile turns the mention into a
push (operate decision 0002's pager). It pages once per outage and
re-arms once no ready change has waited that long. It runs inside the
merger, so a merger that is down pages nothing: the watchdog check for
that is [operate-page-gate-broken-30-min](../../operate/docs/issues/operate-page-gate-broken-30-min.md).

A landing a forge refuses (`github refused main: ...`, such as a ruleset
GitHub added) is about the forge, not the change: the change keeps its
wait, so it counts toward the page, and the gate retries the oldest one
every 5 minutes (`REFUSED_RETRY_MS`). When one lands, every refused change
is retried. Before 2026-12-08 a refusal blocked the change for good and
reset its wait, so a ruleset that refused every landing for hours paged
nobody.

### Clearing a stop

A stop for a main the ledger never landed (someone merged on a forge
without the gate, such as GitHub auto-merge) clears only by a reviewed
break-glass deploy: a PR sets `ADOPT_MAIN` in `wrangler.toml` to that exact
commit, Jim approves it, and it deploys from the PR, since the stopped
gate can't land it. The steps are the break-glass runbooks
[the gate is stopped](../../reliability/docs/runbooks/break-glass-gate-stopped.md) and
[deploy a commit not on main](../../reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md). The coordinator adopts that commit as
main, the forge still at the old main gets a catch-up lease, and the gate
then lands the PR itself. The next merger PR removes `ADOPT_MAIN`. A forge that was down is
left out of `forges` and caught up later. Unknown fields, such as the
per-forge `outcomes`, are ignored.

### The coordinator lands it itself (forge decision 0007)

With `COORD_LIVE` and `COORD_PUSH` both `"1"`, no gate job is needed: the
coordinator takes leases itself (runner `coordinator`), continuously: whenever
a lease for it is ready, the Durable Object sets an alarm for now, and the
alarm lands it. Each alarm is a fresh invocation with its own
subrequests (`SUBREQUESTS`, 250 of Workers Paid's 10,000), and the report that ends a landing sets the next alarm while
another change is ready, so landings follow one another back to back and
stop only when the queue is empty. A failed landing doesn't chain: the next
try waits for the minute cron, so a forge that keeps refusing can't loop.
The every-2-minutes cron, which the old merger no longer uses once live, is
the backstop should an alarm be late or lost. A run (alarm or cron) lands
up to 3 leases one after another while a worst-case lease (120 subrequests)
still fits. It never speaks git to GitHub (forge decision
[0019](../docs/decisions/0019-github-inside-its-documented-limits.md),
rule 2): GitHub's front door rate limits git from Cloudflare's shared
addresses with no documented rule, so every GitHub read and write goes
through the REST API as the gate App
([`src/github_api.rs`](src/github_api.rs)). For a landing it:

1. Reads the head's commits (up to 300 deep, `WALK_DEPTH`) from the first
   forge that has them, GitLab's git first, then the change's own forge:
   over git from GitLab (`tree:0`, one fetch), or
   `GET /commits?sha=<head>&per_page=100&page=<n>` from GitHub (up to three
   calls, the second only for a branch over 100 commits). A GitLab that
   holds the head holds every file under it, so nothing of the change is
   read through GitHub's API for it (2026-12-22: #1881, 703 new files and
   104 commits, couldn't land through GitHub's API alone). Then it checks
   the lease's main is the head or an
   ancestor. The squash's tree is then the head's own tree. If main moved
   since the branch's base, it also fetches main's commits, finds the merge
   base (the newest commit both histories share that no other shared commit
   descends from, as `git merge-base` picks; before 2026-12-08 it took the
   nearest by distance, which for a branch that had merged main in could be
   the old fork point, and refused PR 1299 for a change it already had), and merges the base, head and main trees path by path
   ([`src/trees.rs`](src/trees.rs)), reading only the trees along changed
   paths (one round per directory level, at most 8; on GitHub one
   `GET /git/trees/<sha>` a tree). A folder both sides added is merged like
   any other, from an empty one. A regular file both
   sides changed is merged by lines like `git merge-file`
   ([`src/lines.rs`](src/lines.rs), histogram diffs): its three versions are
   fetched, and the merged file goes in the push with the new trees. If both
   sides changed the same or neighbouring lines differently, a file is
   binary or over 512 KiB, a symlink or submodule changed on both sides, or
   one made a file what the other made a directory, the lease fails with a
   note to update the branch.
2. Builds the commit from the lease with `forge_commit`, and signs it once
   for both forges when `SIGN_COMMITS` is `1`
   ([forge decision 0022](../docs/decisions/0022-gate-signs-with-one-ssh-key.md)).
3. Reads first: for a forge that doesn't hold the head (GitLab, for a
   branch pushed before the relay copied every push there, or one it missed), reads everything it lacks
   through GitHub's API before any main moves. If those reads can't finish
   (the run's subrequests, a limit answer), the landing couldn't finish (step
   4) and no forge's main moves (2026-12-21: #1831 landed on GitHub
   alone, [incident](../../operate/docs/incidents/2026-12-21-gate-split-1831.md)).
   Then it moves main on each forge in the lease, GitHub first, from the old
   main, so a forge whose main moved refuses it. On GitLab it pushes a pack
   of the commit (and any merged trees). On GitHub it makes each new object
   with one Git Data API call, text files inside their tree's call, a
   second apart (rule 5), at most 40 a landing, checks each answer is the
   very ID git gives (main's SHA must match on both forges), then
   `PATCH /git/refs/heads/main` without force: GitHub refuses one that
   isn't a fast-forward (diverged).
   If the first forge reads the push and declines main by its own rules (a
   ruleset, a hook, a permission), the lease fails with that reason and no
   other forge gets the commit: landing it on GitLab alone split main on
   2026-12-08, when GitHub declined #1193. The GitLab push asks
   for `side-band-64k`, and GitHub's API answers with its reasons, so the
   log carries the forge's own words. A forge missing the head's objects
   gets them from the other forge: from GitLab, a git fetch (want the head,
   have main) whose trees and files GitHub's API then makes; from GitHub,
   the trees along the landing's changed paths and their new files, read
   through the API and rebuilt as git objects for the GitLab push.
4. Reports: the forges it landed on, `diverged` (a stop) if a forge's main
   moved, or `not finished: <why>` when anything fails before the first push
   to a main (a read, the sign-in, the run's subrequests). That ends the
   turn, so the next change can land. The change keeps its wait, shows the
   reason as `blocked`, counts toward the 30-minute page, and is tried again
   after 5 minutes, then 10, 20, 40 and at most 60 (`unfinished_wait_ms`), so
   one that keeps failing can't take every turn. Before 2026-12-23 such a
   landing reported nothing: #1996 held the gate for 15 minutes and stayed
   first in line. Only a landing it pushed that no forge confirmed still
   reports nothing: a main may have moved, so nothing else lands until the
   lease runs out. A landing lease that runs out, this way or because the
   Worker stopped, counts as one that couldn't finish.

A catch-up lease reads canonical main from a forge that has it (have the
behind forge's main) and moves the one behind. From GitHub that means the
gate's own landings rebuilt from GitHub's commit list (its times are in
UTC, as the gate writes them; any other commit is refused) and each one's
new trees and files. A catch-up that
reaches no forge holds the next one for a minute (`CATCH_UP_BACKOFF_MS`),
so a forge that declines main isn't pushed to every few seconds.

Before each push it reads that forge's main (GitLab's ref advertisement,
GitHub's `GET /git/ref/heads/main`): at the new commit already counts as
landed (an earlier run got there). Anywhere else still pushes: right after
a push, a forge's main can read stale for seconds (2026-12-01, lease 111),
so the forge itself decides whether it diverged.

**A limit answer stops the run** (rule 3): a 429 from either forge, or a
GitHub 403 with no calls left, a `Retry-After` or "rate limit" in its
words. The run makes no more calls and the coordinator holds every lease
for GitHub's `Retry-After`, until its `x-ratelimit-reset`, or 15 minutes
(`State::git_wait`), with GitHub's request id in the log.

GitHub main is deny by default ([infra decision 0002](../../infra/docs/decisions/0002-deny-by-default-main.md)):
its `Main` and `CI` rulesets let only the doors in code (`DOORS`, today the
jimhillr-gate App) push, and `Main history` lets nobody force-push or delete
it. The gate only fast-forwards, so it never needs a way past `Main history`. The GitLab push mirror to GitHub is gone (Jim deleted it 2026-12-05):
nothing but the gate may write either main. It had been left on after the
cutover, and at 06:26 UTC that day it force-pushed GitLab's older main over
GitHub's, which stopped the gate until both forges read the same main
again.

GitHub gets a one-hour contents-write token from the jimhillr-gate App,
once the ruleset bypass above is in place. GitLab gets `MERGE_TOKEN`. A run is about 9
subrequests, up to 13 when a forge is missing objects, plus up to 9 for a
tree swap (main's history and one fetch per directory level): at most
about 22, plus one GitHub read per changed tree and new file when GitLab lacks the branch (about 80 for a 36-file change). The relay copies every push to GitLab, so that is rare; a change stuck on it lands once its head is pushed to the relay's `/git/copy/<branch>.git` ([secrets/service](../../secrets/service/README.md#relay)).

Known gap: a run that pushes but never reports (the Worker stopped
mid-run) leaves a forge at a commit the ledger doesn't know. The retried
lease has a new lease number in its `Gate-run` trailer, so its commit
differs, the push is refused as diverged, and landings stop for a person
to look. Fail closed, but noisy.

The merger never merges through GitHub's API: a squash there would make
a commit only GitHub has.

## Safety

- Commits it lands name the MR's author (an agent account for agent work) as
  author, and the `forge-gate-merge` token's bot as committer. Jim appears
  only in `Approved-by:` trailers (AGENTS.md, conformance case 13).

- Holds the only Maintainer token, `MERGE_TOKEN`, as a Worker secret that Jim
  sets in the dashboard. It's never in git, CI variables or an agent session.
- Besides landing changes, all it writes on GitLab with that token is the
  project settings listed in `src/gitlab_settings.rs`, and its own signing
  public key and committer address on the token's own account, once an hour
  if missing (`src/gitlab_identity.rs`, forge decision 0022).
- Fails closed: with no token, every run logs an error and does nothing.
- `DRY_RUN = "1"` (the default) logs what it would do and writes nothing.
  Switching it to `"0"` is a one-line MR.
- At most 40 API calls and 2 writes per run, under the free plan's 50
  subrequests. It stops on any rate-limit answer.
- The fetch handler answers `GET /health`, `GET /version.json` (the deployed commit, deploy/AGENTS.md), the coordinator's read-only state, the gate job's OIDC-verified lease and report, and the signed GitHub webhook. A webhook can only make the gate read GitHub sooner: what lands is still decided by the same reads and rules.

## Code

[`src/decide.rs`](src/decide.rs) is the pure decision (`cargo test`).
[`src/wire.rs`](src/wire.rs) is git's smart-HTTP push by hand: object IDs, a
pack and the `git-receive-pack` request and report, so the coordinator can
land one commit on GitLab with no git binary or CI runner (forge
decision 0007). [`src/github_api.rs`](src/github_api.rs) does the same for
GitHub through its REST API: the calls that make each object, checked
against git's IDs, and how GitHub's answers read. [`src/fetch.rs`](src/fetch.rs) reads objects by ID with a protocol
v2 fetch (with deltas) from either forge. Their tests check IDs and packs
against real git, and the request bytes against the 2026-11-30 test push
that both forges accepted with the same SHA. [`src/land.rs`](src/land.rs) is
the landing's rules and [`src/land_glue.rs`](src/land_glue.rs) runs them.
[`src/lfs.rs`](src/lfs.rs) finds LFS pointers
and decides when one holds a change.
[`src/gitlab_settings.rs`](src/gitlab_settings.rs) is the GitLab project
settings the gate keeps, and
[`src/gitlab_identity.rs`](src/gitlab_identity.rs) its own account there.
[`src/lib.rs`](src/lib.rs) is the workers-rs glue, built only for wasm.

Live at <https://jimhillr-forge-merger.jim-hill-r.workers.dev/health>.
Token setup: [forge-merger-token.md](../docs/runbooks/forge-merger-token.md).
