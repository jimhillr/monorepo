# A recreated "CI" ruleset made GitHub refuse every landing, and nobody was paged (2026-12-08)

- Status: open. Waiting on Jim to let the gate past the ruleset.
- Severity: SEV2. Delivery stopped on every forge; no end user affected.
- Opened: 2026-12-09 00:10 UTC, by the thread "Make the merge gate land within 60 seconds", while timing the first landing with the gate webhook on ([#1353](https://github.com/jimhillr/monorepo/pull/1353)). The refusals began at 22:33 UTC on 2026-12-08.
- Resolved: not yet
- Commander: "Make the merge gate land within 60 seconds"
- Systems: GitHub main's rulesets, the `infra` GitHub stack ([infra/src/stacks/github.rs](../../../infra/src/stacks/github.rs)), the merger Worker's coordinator

## Summary

At 22:21 UTC an infra apply, run after [#1346](https://github.com/jimhillr/monorepo/pull/1346) landed, created the `CI` ruleset the GitHub stack declares: main requires the "CI result" check from GitHub Actions, with nobody on the bypass list. The gate lands each change as a new squash commit it pushes itself, which has no checks yet, so GitHub refused every landing from 22:33 ("GH013 ... Required status check "CI result" is expected"). Main stayed at `b61ad945` on both forges, so nothing split. Two gate faults made it worse: each refused change was blocked for good, and the block reset its wait, so the 30-minute page never fired.

## Impact

- **End users:** none.
- **Delivery:** no landing from 22:33 UTC. About 14 approved PRs were each refused once and blocked, [#1353](https://github.com/jimhillr/monorepo/pull/1353) among them.
- **Money:** $0.
- **Jim's time:** none yet; he wasn't paged.

## Timeline

All times UTC, from the coordinator's Workers logs and the GitHub rulesets API.

| Time | What happened |
| --- | --- |
| 2026-12-08 22:15:14 | Lease 644 lands #1346 (`b61ad945`), an `infra` change. |
| 22:21:22 | The `CI` ruleset is created on main (rulesets API `created_at`). |
| 22:33:20 | Lease 645 is refused by GitHub; every landing after it is too (leases 645 to 658). |
| 22:40 | Jim turns on the gate webhook; deliveries start. |
| 2026-12-09 00:05:50 | Jim approves #1353. The webhook makes the gate read GitHub at 00:05:52. |
| 00:07:30 | Lease 658 for #1353 is refused. |
| 00:10 | This record's thread finds the ruleset and asks Jim to put the gate App on its bypass list. |

## Root cause

The `infra` GitHub stack still declares the `CI` ruleset from before the gate wrote main, created with no bypass ("who may bypass a ruleset is Jim's alone", IAC-005). A required status check on main can't be met by a commit the gate makes and pushes in one step, so the ruleset and the gate can't both hold without the gate App on the bypass list.

## Follow-ups

- Jim: add the `jimhillr-gate` App to the `CI` ruleset's bypass list (or delete the ruleset). Asked in the thread.
- [x] Gate: a forge refusing main keeps the change waiting, pages after 30 minutes, and retries the oldest every 5 minutes; a landing retries them all (this PR).
- [x] Stop the GitHub stack declaring a ruleset the gate can't pass: the `CI` ruleset carries the gate App ([#1363](https://github.com/jimhillr/monorepo/pull/1363)), and every ruleset on main now takes its doors from one list in code, with guard IAC-006 failing any plan that would lock the gate out ([infra decision 0002](../../../infra/docs/decisions/0002-deny-by-default-main.md)).
