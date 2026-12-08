# Read why GitHub declined a push to main

- **Kind:** on demand, whenever the merge gate logs "push declined due to repository rule violations"
- **Status:** closed 2026-12-08 (HUM-CZJH) without running it: the cause was found another way (the jimhillr-gate App lacked Workflows write; [incident](../../../operate/docs/incidents/2026-12-08-gate-split-main.md), fixed by [PR 1325](https://github.com/jimhillr/monorepo/pull/1325)). Jim couldn't find rule insights on the day; check where GitHub shows them before using this again.
- **Time:** about 3 minutes, on a desktop browser
- **Cost:** $0

## What it's for

GitHub checks every push to `main` against the `Default` ruleset and
answers a declined one with "push declined due to repository rule
violations". The rule that failed, and why, is in the repository's rule
insights. The merge gate needs that answer to know whether GitHub will
ever take the commit (2026-12-08: GitHub declined the gate's push of
`e6499ec3`, #1193, and main split between the forges; see
[the incident](../../../operate/docs/incidents/2026-12-08-gate-split-main.md)).

## Why a person

Rule insights and the rule-suites API are for repository admins only. The
agent and gate tokens get 403 there, and they can't read the ruleset's
bypass list either. The page doesn't show in GitHub's mobile layout.

## Before you start

- A desktop browser, signed in to github.com as `jimhillr` (the repo's admin).
- The time of the declined push, from the thread or the merger's log.

## Steps

1. Open <https://github.com/jimhillr/monorepo/settings>.
2. In the left sidebar, under "Code and automation", click **Rules** to
   expand it, then **Insights**.
3. Filter: branch `main`, actor `jimhillr-gate`, status **Fail**, time
   around the declined push.
4. Open the row. It lists each rule evaluated and which failed (for
   example "Require signed commits" or "Require a pull request").
5. Paste the failing rule into the thread, or into this issue file's PR.
6. While on the ruleset page (**Rules > Rulesets > Default**), note who is
   on the **Bypass list** and with which mode: only `jimhillr-gate`,
   mode **Always**, is expected
   ([github-gate-ruleset](../../../forge/docs/runbooks/github-gate-ruleset.md)).

## Verify

The thread names the failing rule, and the recovery issue
`forge/issues/gate-refused-main-recovery.md` records the choice made.

## Secrets and permissions

No secrets. Repository admin on `jimhillr/monorepo`, which only Jim has.
