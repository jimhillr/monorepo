# 0002. Two piles of evals, each with its own light

- Status: Proposed (Jim chose when the automated light is green, item 1, on
  2026-12-29; he decides the rest by reviewing the pull request that adds it)
- Date: 2026-12-29
- Asked by: Jim, 2026-12-29: "Can we separate our eval coverage into two
  piles? Use s1 for automated evals and then human tasks for production
  evals? The pane dashboard should be green if s1 evals are good to go. With
  a separate light indicating human evals are required."
- Changes: the Eval coverage light of
  [0001](0001-what-counts-as-production.md). What counts as production proof
  there still holds, and still sets each project's own light and badge
- Builds on: [deploy 0004](../../../deploy/docs/decisions/0004-deploy-deliver-distribute.md)
  (`s1`), [human checks](../../../standards/docs/evals.md#human-checks)

## Context

Pane had one light, Eval coverage: the share of `must` requirements proven
in production, green from 80%. It was 19.1% on 2026-12-29, so it was red
whether or not anything was broken, and it mixed three things: evals that
fail, evals nobody has written, and checks only Jim can do.

## Decision

1. **Automated evals** is every eval a machine runs before a release. Its
   light is green when every one that has run passes, red when one fails,
   whatever share of the musts that is. The words under it always say what
   green leaves out: how many musts have no passing one, how many evals have
   no result yet, and how much is proven in production.
2. **Human evals** is every production check only a person can do (the
   `human-check` kind). Its light is yellow while one waits, red when the
   last answer was "not ok", and green when none waits. Each one waiting is a
   task in `issues/human/`. It never colours the automated light.
3. **The daily checks of live sites are in neither pile.** They are automatic
   and in production, and already have a light, Live checks.
4. **The automated pile runs in CI until `s1` exists.** `s1` is designed and
   not built. When it is, evals that need a real Worker and database, or a
   signed-in persona, run there
   ([to-do](../../issues/automated-evals-in-s1.md)).
5. **Evals in `s1` never hold a deploy.** Only the rehearsal of a risky
   change does (deploy 0004, items 21 to 25: Jim, 2026-12-24, didn't want
   `s1` to become a bottleneck). They run on their own schedule and turn the
   light red.
6. **Personas sign in only before a release, never on the live apps**
   (HUM-62JY, option A). No account or password is made for it.

## Where it starts

On the results stored on 2026-12-29: 932 automated evals pass, one failed,
and 100 have no result yet. 158 of 220 musts have a passing one. Five human
evals wait, none ever answered.

- The failing one, Bogan's BOGN-005, named a test nobody has written. It is
  out of `bogan/evals.toml` until
  [its to-do](../../../bogan/issues/first-version-evidence-records.md) adds
  both, and BOGN-005 counts as a must with none.
- Of those with no result, 43 are load evals whose results are
  [never stored](../../issues/load-results-never-stored.md). The rest are
  pay's and product_db's, which landed that day.
- Ten evals wait for an agent judge that isn't built and are in neither pile.
  Five are about apps people use, so a person can do them
  ([to-do](../../issues/judged-evals-to-the-human-pile.md)).

## Options considered

| Option | Cost | Why not |
| --- | --- | --- |
| **Green when every automated eval passes (chosen here)** | $0 | |
| Green when they pass and 80% of musts have one | $0 | Red for a long time (projects average 50%), so it can't say whether something broke |
| Keep one light | $0 | Red today with nothing broken |

## Downsides

- A green light can sit above many musts with no eval at all. The words, the
  project lights and the to-dos triage files carry that, not the colour.
- An eval that was never written can't fail, so deleting one turns the light
  greener. The reviewer app never approves a change to an `evals.toml`, so
  every such change comes to Jim.

## Cost at scale

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now | $0: the lights read a file the job runner already makes | None | This PR; `s1` itself is deploy 0004's cost |
| 5x | $0 | The eval results file, 10 runs kept per eval | None |
| 100x | $0 | The same file, split by project | One PR |
