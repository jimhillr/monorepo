# forge decision 0023: fix a broken main fast instead of adding checks before merge

- Status: Accepted (Jim, 2026-12-30, in his own words below). The 20 minute
  target is the implementing agent's proposal.
- Date: 2026-12-30
- Deciders: Jim
- Asked by: Jim, 2026-12-30 00:00 UTC: "we have to balance perfection in pre
  merge checks with ci cost and merge velocity. i am okay with the occasional
  conflict as long as we can fix it quickly if the benefit is reduced ci
  cost."
- Changes: the "Safer landing" part of the
  [merge gate roadmap](../plans/2026-12-merge-gate-roadmap.md) and phase 4 of
  the [run CI once plan](../plans/2026-12-run-ci-once.md), which held a
  change for a fresh run when `main` had moved.

## Context

Checks run on a change's own base. When `main` has moved, nothing tests the
two together, so two changes that each pass can break `main`. On 2026-12-29
[#2413](https://github.com/jimhillr/monorepo/pull/2413) and
[#2414](https://github.com/jimhillr/monorepo/pull/2414) did, and
[#2424](https://github.com/jimhillr/monorepo/pull/2424) repaired it 53
minutes later. About 8 of those went on noticing, 37 on getting a repair
written and green, and 8 on approval (from the coordinator's log, to the
nearest few minutes). Deploys of pane and Blue Eel waited.

Four such breaks were found in 25 days
([survey](../research/2026-12-file-collisions.md)). A second run for every
change that lands on a moved `main` would have caught them, and would have
been paid for by nearly every landing.

## Decision

1. **No check is added before merge to catch two changes that break `main`
   together.** The gate doesn't hold a change, or run its checks again,
   because `main` moved. A real conflict still waits, as today.
2. **Prevent it by design first.** Files are laid out so changes don't meet
   ([files that merge](../../../standards/docs/files-that-merge.md)). That
   costs no CI.
3. **Repair `main` within 20 minutes** of the landing that broke it, down
   from 53. A repair of `main` goes ahead of other work, changes only what
   restores `main`, and is brought to Jim at once.
4. **A new pre-merge check has to earn its minutes.** A change that adds one
   says what it caught or would have caught, how often, and its minutes per
   change. If a cheap repair afterwards does the job, it isn't added.
5. **This never trades away users' safety.** Checks for secrets, privacy,
   security and data loss stay before merge whatever they cost, and a deploy
   still needs its own checks to pass: a broken `main` may wait, a broken
   product may not go out ([user trust](../../../standards/docs/user-trust.md)).

[Decision 0017](0017-the-gate-starts-the-run-it-trusts.md) stands: it moves
the one paid run in front of the landing and removes the others, so it isn't
an added check. When it is built, its cost and wait are weighed against
point 4 first.

## Cost at scale

| | Now | 5x projects | 100x projects |
| --- | --- | --- | --- |
| Money a month | $0 | $0 | $0 |
| CI minutes added | None before merge. After it, only the projects of a landing that overlapped another: about 1 landing in 13 | The same share of 5x the landings | Same share; needs runners of our own by then |
| Claude Code effort | About 4 repairs a month | About 20, if breaks grow with landings | Layout rules must hold, or repairs outgrow the saving |

Tightest free limit: GitHub Actions minutes, once the repository is private.
