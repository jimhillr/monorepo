# forge decision 0007: the gate pushes one commit to both forges

- Status: Accepted (Jim, 2026-11-30 00:48 UTC, chose option A: "Gate pushes it itself (no CI)")
- Research: [Build the commit once, push it twice](../research/2026-11-two-forge-landing.md)
  compares eight options with sources.
- Builds on: forge plan 2026-11-two-forges-no-primary.md (MR !84), the
  coordinator (!86, !109), `chores land` (!85) and Gate Land (!108)

Jim, 2026-11-30: "I would like to find a decision in which GitHub or gitlab
is not a single point or failure. If GitHub is down. Our gitlab flows need
to still work and vice versa." And: "Why can't the [gate] just run git and
do the work?"

## How it works today

GitLab is the only writer of main and push-mirrors it to GitHub. The merger,
a Cloudflare Worker, merges approved GitLab MRs. GitHub Actions only runs
CI, because its minutes are free and GitLab's are not. If GitLab is down,
nothing lands. If GitHub is down, MRs whose CI ran there stall.

## Recommended: the coordinator writes the commit and pushes it itself

Git's wire protocol is plain HTTPS, so the Worker can push without a git
binary or a CI job. For each ready change it:

1. Builds the landing commit object: the change's squashed tree, parent
   main, author and committer jimhillr-gate, both dates the time the change
   became ready, and the trailers. Same inputs give the same SHA on every
   forge.
2. Gets the tree without a checkout. If main hasn't moved since the change's
   base, the tree is the head commit's tree, which both forges already have,
   because agents push branches to both. If main moved, it starts from
   main's tree and swaps in the change's files along their paths, reading
   tree entries through either forge's API. If both touched the same file,
   the change is held for its author to update (this is the file-overlap
   check, epic `Land safety`).
3. Pushes a small pack (the commit plus any new tree objects) to each
   forge's `git-receive-pack` with no force. GitHub gets the one-hour
   jimhillr-gate App token, which the ruleset already lets bypass. GitLab
   gets the merger's existing Maintainer token.
4. Pushes to whichever forges are up. A forge that was down is caught up
   later with the same commit, as a fast-forward. A forge whose main moved
   some other way stops all landings until a person looks.

```mermaid
flowchart LR
  A[Approved, green change<br/>on either forge] --> C[Coordinator<br/>Cloudflare Worker]
  C -- same commit, git push over HTTPS --> M1[GitHub main]
  C -- same commit, git push over HTTPS --> M2[GitLab main]
```

So neither forge's CI or availability is in the landing path. Approvals and
checks count from whichever forge has them: during a GitHub outage GitLab CI
runs the checks, and during a GitLab outage GitHub Actions does.

### Options checked (details and sources in the research)

| Option | Cost | Identical SHA | Why not the main path |
| --- | --- | --- | --- |
| Git objects and push from the coordinator, in Rust (chosen) | $0, Workers Free | Yes, the same bytes to both | Hand-written pack code; wide changes need several runs |
| GitHub and GitLab REST APIs | $0 | No: GitLab's commits API can't set the committer or dates | SHAs always differ |
| Cloudflare Containers or Sandbox (real git) | Workers Paid, $5 a month or more | Yes | Breaks the free-tier rule |
| Cloudflare Artifacts | Workers Paid, billed since 2026-11-19 | Not applicable | Can't push out to other forges |
| isomorphic-git in the Worker | $0 | Yes | JavaScript, CPU-heavy, file-mode bug in its memory filesystem |
| Forge mirroring | $0 for GitLab push mirrors | Yes, for mirrored refs | One forge becomes the only writer; two-way mirrors race (GitLab's own docs) |
| Third-party merge queues | Free tiers to $50 per developer a month | No | All GitHub-only, and a new vendor |
| Gate job on either forge's CI | $0 within quotas | Yes | Depends on runners and cross-forge secrets: the fallback below |

The coordinator is a Durable Object, which the docs give 30 s of CPU per
request or alarm, so the git work runs there rather than in a 10 ms Worker
call, and a wide change can be spread over alarms. Both figures are to be
verified on Free before building. The first build step is a test push of a
hand-built pack to scratch repos on both forges, checked against real git.

### Build notes (with the second opinion in MR !113)

- Read objects with git fetch protocol v2 (want by object ID,
  `filter=blob:none`), one client for GitHub, GitLab and later Forgejo,
  rather than each forge's REST tree API.
- Store the commit bytes and pack in the Durable Object before the first
  push. Retries and catch-up re-send the stored bytes and never rebuild them.
  A forge missing blobs is caught up by piping a fetch into a push.
- Measured on the last 40 landings: commit plus trees median 3.8 KB, largest
  24 KB.
- Every push names the expected old main. A refusal means diverged: stop.
- On a same-file overlap, the forge's trial merge (GitHub
  `refs/pull/N/merge`, GitLab's merge ref) may supply the tree, after
  checking its parents are the ledger's main and the approved head.
- One Rust crate builds the commit bytes for both the Worker and
  `chores land`.
- GitLab Free protects main only by role, so jimhillr-gate and Jim must be
  the only Maintainers. The GitLab push mirror turns off in the same step
  that landing turns on.

### Fallback: the gate job on either forge's CI

Break-glass only, since it is the one path where a forge's CI holds a
credential that writes the other forge's main. If the in-Worker push hits a limit (the 10 ms CPU or 50 subrequests on a
big change), the same lease goes to `chores land` in Gate Land on GitHub
Actions (!108), or on GitLab CI when GitHub is down. GitLab is started on
demand, so it costs GitLab minutes only during a GitHub outage, about 1 to 2
minutes per landing.

### Amendment: the CI fallback is removed (2026-12-12)

Asked for by: Jim, 2026-12-12, on PR [#1489](https://github.com/jimhillr/monorepo/pull/1489): "I don't want it building anything at runtime. Also, gate runs on cloudflare now. Are the parts we use in chores reused or can we just pull them out of chores and make them specific code paths owned by the gate?"

With `COORD_LIVE` and `COORD_PUSH` on, the coordinator hands every lease to itself, so the Gate Land job above never got one, yet it kept a GitLab token that pushes main in the `gate` environment and ran a `chores` binary downloaded from a release any contents writer could replace (adversarial review AR-01). `chores land` was used only by that job; the Worker has its own landing code (`forge/merger/src/land.rs` and the `forge/commit` crate). So:

1. `.github/workflows/gate-land.yml` and `chores land` are deleted. The gate's landing code lives only in `forge/merger` and `forge/commit`, which the gate owns, and nothing is built or downloaded when a change lands.
2. A lease the Worker can't land fails with its reason and is tried again on a later run, as before. One that can never fit (a branch more than 300 commits from main (100 until 2026-12-22), or a change too big for one Worker run) needs its branch updated onto main or split; no job takes it over. If Cloudflare itself is down, landings pause on both forges (fail closed) and the break-glass runbooks in `reliability/docs/runbooks/` apply; there is no CI path that writes main.
3. The `gate` environment and its `GITLAB_GATE_PUSH_TOKEN` were deleted by Jim the same day (HUM-4TSB, `standards/docs/runbooks/remove-gate-environment.md`). The coordinator's `/v1/lease` and `/v1/report` endpoints and its OIDC pins for the job stay until a follow-up removes them (`forge/issues/remove-ci-lease-endpoints.md`); with no workflow in the `gate` environment on main, nothing can pass their check.

Cost at scale: $0 Now, at 5x and at 100x; it removes 288 scheduled runs a day that each did nothing. Claude Code effort: this PR, and about half a session for the endpoint cleanup.

## The coordinator itself

It runs on Cloudflare, which is neither forge and is our approved edge
vendor. If Cloudflare is down, landings pause on both forges (fail closed),
while CI, reviews and approvals keep working. Jim's break-glass was one
hand-approved Gate Land run with a lease file; since the 2026-12-12
amendment it is the runbooks in `reliability/docs/runbooks/`. A standby coordinator on
another vendor isn't worth it yet: it needs another vendor, and a way to
stop two coordinators writing at once.

Cloudflare has had long outages (2 h 28 min on 2025-06-12, with SQLite
Durable Objects at up to 22% errors, and about 6 hours of disruption on
2025-11-18), and Workers Free has no SLA. So the coordinator's state must be
rebuildable from the forges, every landing safe to retry, and every push a
compare-and-swap on main: an outage then only delays landings.

## Cost

- In the Worker: $0 and 0 CI minutes for landing, on Workers Free. That's a
  few subrequests per landing plus one or two per forge push.
- Build: about one day of agent time over 2 MRs (the pack and push code with
  tests, then tree swapping for when main has moved).
- Fallback CI path: 0 GitHub cost on a public repository. On GitLab, about 1
  to 2 minutes per landing, and only while GitHub is down.

## Credentials

- In-Worker landing needs no new secret. It uses the App key and the GitLab
  token the merger already holds.
- `GITLAB_GATE_PUSH_TOKEN` (Gate Land's GitLab push token) is only needed
  for the CI fallback. It can wait until the fallback is turned on.

## Downsides

- Cloudflare stays the one place whose outage pauses landings. It doesn't
  break CI or reviews, and nothing lands wrong.
- We own a small git pack writer, so it needs good tests: build a commit,
  then check its SHA against real git in the merger's tests.
- A very large change may not fit one Worker run. It then goes to the CI
  fallback.
