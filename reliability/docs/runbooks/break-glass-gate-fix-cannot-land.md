# Break-glass: the gate is broken and its fix can't land

Part of the [break-glass disaster recovery plan](../plans/2026-12-break-glass-dr.md), procedure 2.

- **Who:** Jim approves; the incident commander thread does the rest.
- **When:** the merger Worker (`jimhillr-forge-merger`) is down, crashing or landing wrongly, so no PR lands, including the one that fixes it. Not for a gate that is only slow.
- **Cost:** $0. **Permissions:** procedure 3's; for a rollback, Jim's Cloudflare dashboard. **Secrets:** none.

## Steps

1. **Open the incident** (SEV2) by the [incident response runbook](../../../operate/docs/runbooks/incident-response.md).
2. **If the gate may be writing wrongly, stop it writing first.** Roll the Worker back to its last good version in the Cloudflare dashboard (Workers > `jimhillr-forge-merger` > Deployments), as in the [deploy break-glass runbook](../../../deploy/docs/runbooks/break-glass-deploy.md). A rollback runs code that was on main, so it needs no further step here. If the last good version works, stop: land the fix normally.
3. **Otherwise fix forward:** open the smallest PR that fixes the merger, with green checks. Jim approves its head commit.
4. **Deploy it from the PR** by [procedure 3](break-glass-deploy-unlanded-commit.md) with `project` `forge/merger`.
5. **Verify:** `GET /health` and `GET /version.json` name the PR's head; `GET /v1/coordinator` shows the queue moving; the gate lands the fix PR itself.

## Back to normal

- The fix PR is on main, and the next push-main run redeploys the merger from main.
- Both mains are the same SHA.
- The incident names why CI didn't catch the break, with an issue to make it catch it next time.
