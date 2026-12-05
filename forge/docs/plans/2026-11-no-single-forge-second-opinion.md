# No single forge to fail: a second opinion

- Status: research, 2026-11-30. Docs only, lands no code.
- Asked by: Jim, 2026-11-30, for an independent view beside
  "the gate lands in the Worker" (`2026-11-no-single-forge.md`, MR !112).
  This view was formed before reading !112, then compared with it.
- Builds on: two forges, no primary (MR !84, adopted), the coordinator
  (`forge/merger`, !86) and `chores land` (!85).

## Verdict

**Agree with !112: the coordinator builds the landing commit and pushes it
to both forges itself, in Rust, with no CI runner in the path.** Nothing
here needs a new decision from Jim. This document adds six changes to how
!112 does it (below), each small, and a fuller look at the options the
note asked about.

What was checked: the adopted plan and the merger code on main, the repo's
real numbers (below), and Cloudflare's current limits and pricing by web
search on 2026-11-30. Cloudflare's docs site could not be opened from this
session, so two figures are marked "to verify".

## The goal, restated

1. Neither forge is needed to land a change on the other.
2. `main` has the same SHAs on GitHub and GitLab.
3. No CI runner in the landing path (Jim: "why can't the gate just run
   git").
4. Long term, CI that doesn't belong to a forge.

## Two findings that shape everything

**Identical SHAs come from pushing the same bytes, not from rebuilding.**
A commit's SHA is the hash of its bytes. If one builder makes the commit
object once and sends those exact bytes to both forges, the SHAs match by
construction. Fixed timestamps (the adopted plan's "deterministic commit")
only matter when a second builder has to make the commit again. So the
simplest safe design builds once, stores the bytes, and only ever re-sends
them.

**Landing is tiny.** Measured on the last 40 commits on main (476 trees,
2,382 files, a 6.8 MB pack for the whole history):

| Per landing | Median | 90th percentile | Largest |
| --- | --- | --- | --- |
| New objects (commit, trees, files) | 13 | 19 | 390 |
| Pack with everything | 22 KB | 49 KB | 144 KB |
| Pack with only the commit and trees | 3.8 KB | 3.8 KB | 24 KB |

Agents push every branch to both forges, so the files are already there.
A landing normally sends a commit and about 7 tree objects: under 4 KB.
That is why a Worker can do it and a clone is never needed.

## Options

Cost is money per month. Today is about 30 landings a day, 5x is 150, 100x
is 3,000.

| Option | Either forge down | Same SHAs | Cost now / 5x / 100x | Where the push credentials live | Effort |
| --- | --- | --- | --- | --- | --- |
| **A. Git in the Worker, in Rust (recommended)** | Lands on the one that is up, catches the other up later | Yes, same bytes | $0 / $0 / $0 | Only in Cloudflare, where the merger's already are | About 2 thread days |
| B. Git in the Worker with isomorphic-git | Same as A | Yes | $0 / $0 / $0 | Same as A | 1 day, but JavaScript, against the Rust-only rule |
| C. Cloudflare Containers or Sandbox running real git | Same as A | Yes | $5 / $5 / about $5 (Workers Paid; landings fit the included usage) | Same as A | 1 to 2 days |
| D. Gate job on a forge's CI (`chores land`, !85 and !108) | Lands, but needs one forge's CI healthy and a dispatch | Yes, if dates are fixed | $0 on GitHub; GitLab minutes during GitHub outages | Each forge's CI holds the key to the *other* forge's main | Mostly built |
| E. Forge APIs only | GitHub can build an exact commit by API; GitLab can't (its commit API sets its own committer and time) | No | $0 | Cloudflare | Dead end |
| F. Forge merge buttons, merge queues, merge trains | Each forge makes its own commit | No | GitLab merge trains are a paid plan | The forge | Dead end |
| G. Cloudflare Artifacts as a neutral repo | It stores git, it doesn't push or merge; a git client is still needed | Not by itself | Workers Paid only, beta, repo pricing "coming soon" | Cloudflare | Adds a third copy, removes nothing |
| H. Forgejo as a third seat | A third place to land and read from | Yes, it's one more push target for A | Hosting on Flux, later | One more token in Cloudflare | Small once A exists and a host exists |
| I. Forge-independent CI (Buildkite, Woodpecker, own runners) | Covered under "CI" below | n/a | See below | See below | Later |

Why the others lose to A:

- **C** is the honest fallback if A's limits bite: real git, same
  credentials, same failure behaviour, for $5 a month. It breaks the
  free-plan rule today, so it's held in reserve, not built.
- **D** works, but it is the only option where a forge's CI holds a
  credential that can write the other forge's main. A compromised workflow
  or runner on one forge then reaches both. A keeps every push credential
  in one place that no forge can read.
- **E** would make GitHub a dependency of every landing, because only
  GitHub can build the commit.
- **F** can never give one SHA. GitHub's merge queue and GitLab's merge
  trains each write their own commit.
- **G** becomes interesting only if we want the gate to keep its own full
  copy of main on Cloudflare. R2 or the Durable Object can hold the few
  kilobytes the gate needs (change 2 below) on the free plan.

## Where this differs from !112

All six are additions to the same design, not a different one.

### 1. Read and write with git's own protocol, not each forge's API

!112 writes with `git-receive-pack` (good) but reads trees through each
forge's REST API, which is a different shape on each forge and again on
Forgejo. Git's fetch protocol (version 2) can ask any of the three for
exact objects by ID, and can leave file contents out (`filter=blob:none`).
One Rust client, one code path per forge, and a third seat is a URL and a
token. The forge APIs stay for what git can't say: approvals, checks,
comments.

### 2. Store the pack before the first push

Before pushing, the coordinator writes the commit's bytes and the small
pack to its Durable Object (or R2), with the ledger entry. Then:

- A retry after a crash re-sends the stored bytes. It never rebuilds, so
  it can't build something slightly different.
- A forge that was down is caught up from the stored packs, even if the
  other forge is down by then.
- When a forge is missing the files too (the branch never reached it),
  catch-up is a pipe: fetch from the forge that is ahead, stream the pack
  into a push to the one behind. No unpacking, so almost no CPU.

### 3. Run the build in the Durable Object, and measure first

The 10 ms CPU limit is for a Worker request on the free plan. Durable
Objects have their own, much larger CPU allowance per request (30 seconds
by default; **to verify on the free plan**, the docs page couldn't be
opened here). The coordinator is already a Durable Object, so the build
belongs there. First step of the build: a test that burns 100 ms of CPU in
the Durable Object on our account and reports whether it survives. If it
does, the "very large change" fallback in !112 mostly disappears, since
the largest landing in the sample is 24 KB of trees.

Subrequests are the tighter limit: 50 per run on the free plan. A landing
is about 6 (two reads, one token, two pushes, one ledger write), so the
coordinator lands one change per run and uses an alarm for the next.

### 4. Each push carries the main it expects

A git push names the old SHA and the new one, and the forge refuses if its
main isn't the old one. So every push is a compare-and-swap on that forge.
Even with a coordinator bug, or two coordinators, a forge can't be moved
from a main the ledger didn't expect. The coordinator should treat that
refusal as "diverged, stop and ask", which is the adopted plan's rule,
enforced by the forge itself.

### 5. Same file changed on both sides: borrow the forge's trial merge

!112 holds a change whenever main touched one of its files. Many of those
merge cleanly (two MRs adding a line each to `radar.json`). Both forges
already compute a trial merge for every open PR and MR (GitHub's
`refs/pull/N/merge`, GitLab's merge ref API). The coordinator can fetch
that commit, check its two parents are exactly the ledger's main and the
approved head, and use its tree. No merge code of ours, and no forge is
trusted blindly, because the parents are checked. A real conflict still
goes back to the author. This is optional and comes after the simple case;
the Land safety epic (!111) decides whether such a change also needs fresh
CI.

### 6. Keep the CI job as break-glass only

!112 keeps `chores land` on forge CI as the automatic fallback. Because of
the credential point under D, it's safer as break-glass: no push token for
the other forge is stored in either forge's CI until a person turns the
fallback on. Put the commit and pack code in one Rust crate that both the
Worker and `chores land` use, so the break-glass path is the same code,
and Jim can also run it from his own computer with a lease file when
Cloudflare is down.

## Failure cases

| Case | What happens |
| --- | --- |
| GitHub down | Landings go to GitLab. GitHub is caught up from stored packs. Checks come from GitLab CI, started on demand. |
| GitLab down | The same, the other way round. |
| Cloudflare down | Nothing lands; reviews and CI continue. Nothing can diverge, because each forge only accepts the gate's pushes. Break-glass: `chores land` by hand. |
| Coordinator loses its state | Rebuilt from main itself: both mains are fast-forward only and every commit carries its trailers, so the longer main is canonical. |
| Crash between the two pushes | The stored pack is re-sent. One forge is briefly behind, never different. |
| Someone writes main by hand | The next push is refused by that forge (change 4) and landings stop until a person looks. |

Cloudflare stays the one place whose outage pauses landings. That is the
price of one serializer, and it's the right one: a second coordinator on
another vendor would need its own way to stop two writers, which is the
problem again.

## Credentials

- No new secret. The coordinator uses the gate App key (one-hour tokens)
  and the GitLab Maintainer token the merger already holds, as Worker
  secrets.
- GitLab's free plan can't limit pushes to one named user, only to a role.
  So "only the gate writes main" on GitLab means: main allows Maintainers
  only, and `jimhillr-gate` and Jim are the only Maintainers. Worth an
  audit check that `jimhillr-agt` stays a Developer.
- GitLab's push mirror must be turned off in the same step that turns
  landing on, or the mirror and the gate both write GitHub's main.
- The coordinator's fetch handler stays read-only, as today: nothing a
  request sends can make it push.

## CI that doesn't belong to a forge

Agree with !112 that this is aspirational. The useful distinction is
between three things CI gives us, each of which can leave the forge
separately:

1. **The definition.** Already ours: `mise run ci`, defined once.
2. **The verdict.** Today the coordinator reads each forge's check API.
   Later, a runner reports "this SHA passed" straight to the coordinator,
   signed (the OIDC route the lease endpoints already use). The
   coordinator then holds checks by SHA, and where they ran stops
   mattering.
3. **The compute.** This is the only part that costs money.

| Compute | Cost now / 5x / 100x | Notes |
| --- | --- | --- |
| GitHub Actions plus GitLab CI on demand (today) | $0 / $0 / $0 on GitHub; GitLab's 400 minutes only cover outages | Two seats already. Good enough until one is lost. |
| Own runners on Flux (GitHub runner, GitLab Runner, or Forgejo Actions on one host) | Hardware and power, later | The real third seat. Matches forge decision 0002. |
| Cloudflare Containers as a runner | $5 base, then usage: a 10 minute Rust build is cents, 100x is tens of dollars | Cloudflare first, but paid, and Rust builds want more disk and CPU than the small instances have. |
| Buildkite | Free plan is small; then per seat | A new vendor that still needs our own machines to run jobs. Buys a dashboard, not independence. |
| Woodpecker | $0 software, needs a host | Each install logs in through one forge, so it isn't forge-neutral without two installs. Forgejo Actions on the same host does more for us. |
| Cloudflare Workers Builds | Free minutes included | Built to deploy Workers from a connected forge repo. Not a general runner. |

Recommendation: do step 2 (the coordinator holds verdicts by SHA) when the
third runner arrives, and make the third runner a host on Flux. Don't add
Buildkite or Woodpecker.

One more thing landing without rebases changes: the commit that lands was
never tested as a whole. !111's Land safety epic covers it. The cheapest
strong form is the one its "fresh CI" issue describes: push the exact
landing commit to a `gate/try` branch, let either forge test it, then move
main to that same SHA.

## Cost

| | Now (30 a day) | 5x (150) | 100x (3,000) |
| --- | --- | --- | --- |
| Worker and Durable Object requests (cron each minute, one run per landing) | about 1,500 a day of 100,000 | about 1,700 | about 4,500 |
| Subrequests per run | about 6 of 50 | 6 | 6 |
| Stored packs (kept until both forges have them) | under 1 MB | under 1 MB | a few MB |
| CI minutes for landing | 0 | 0 | 0 |
| Money | $0 | $0 | $0 |

At 100x, landings are one every 30 seconds, still serial. Build effort is
about 2 thread days, against the $25 a month Claude Code budget: the
shared Rust crate (objects, pack, push, fetch) with tests against real
git, then the coordinator wiring behind its existing dry-run switch.

## Downsides

- We own a small git client. It must be tested against real git (same
  SHA, pack accepted by `git index-pack`) and against both forges on a
  scratch branch before it touches main.
- The Durable Object CPU allowance on the free plan is unverified. If it
  is 10 ms, change 5 and big landings need option C or break-glass.
- The trial merge in change 5 is a forge feature, and Forgejo doesn't
  expose one, so that path needs two forges up or our own merge later.
- Cloudflare remains the single serializer.

## To verify before building

1. Durable Object CPU per request on the free plan (change 3).
2. That both forges answer a version 2 fetch for a tree by ID with
   `filter=blob:none` using the tokens the coordinator has.
3. That GitHub's `Gate` ruleset lets the gate App's token push main over
   HTTPS, on a scratch ruleset first.
