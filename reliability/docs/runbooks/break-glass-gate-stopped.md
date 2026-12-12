# Break-glass: the gate is stopped and can't clear itself

Part of the [break-glass disaster recovery plan](../plans/2026-12-break-glass-dr.md), procedure 1.

- **Who:** Jim chooses how to restart; the incident commander thread does the rest.
- **When:** the merge gate's coordinator has stopped all merges because a forge's main holds a commit its ledger never landed, and the stop has held an approved PR for 15 minutes or more ([operate-declare-gate-stops](../../../operate/docs/issues/operate-declare-gate-stops.md)). A stop from a split read lifts by itself; wait 5 minutes before starting.
- **Cost:** $0. **Permissions:** read access to the merger's `GET /v1/coordinator`, which is behind Cloudflare Access: open it in a browser signed in as a member of the Cloudflare account; for the restart, procedure 3's. **Secrets:** none.

Precedent: the [2026-12-05 gate stop](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

## Steps

1. **Open the incident** (SEV2: delivery stopped on every forge) by the [incident response runbook](../../../operate/docs/runbooks/incident-response.md).
2. **Stop the second writer first.** Find what wrote main: GitHub's activity for `refs/heads/main`, GitLab's push events, and the commit's committer and trailers (a gate commit has `Approved-by:` trailers and the gate as committer). Turn off whatever wrote it: auto-merge on every open PR, a push mirror, a token. Don't restart while it can write again.
3. **Read the state:** `GET https://jimhillr-forge-merger.jim-hill-r.workers.dev/v1/coordinator` gives the ledger's main and each forge's main. Write both into the record.
4. **Jim chooses one** (one decision card, cost of each):
   - **Adopt** (usual): the unknown commit is fine to keep. The gate takes it as main and catches the other forge up.
   - **Rewind**: the unknown commit must not stay on main (a secret, a broken history, unreviewed code). Use [procedure 4](break-glass-repair-main.md) instead.
5. **Adopt, until [forge-gate-clear-stop](../../../forge/docs/issues/forge-gate-clear-stop.md) gives a standing way:** open a merger PR that sets `ADOPT_MAIN` in `forge/merger/wrangler.toml` to the exact 40-hex commit; it lifts only the stop that names it. Jim approves it, and it goes live by [procedure 3](break-glass-deploy-unlanded-commit.md), since the stopped gate can't land it.
6. **Verify:** `GET /v1/coordinator` shows no stop and both forges at the same main (a catch-up lease may run first); the queue lands the next approved PR within about 10 minutes.

## Back to normal

- The adopt PR itself lands through the gate, and a later PR removes `ADOPT_MAIN` ([forge-remove-adopt-main](../../../forge/docs/issues/forge-remove-adopt-main.md)).
- Both forges' mains are the same SHA, and the ledger names it.
- The incident record has the writer, the fix that stops it happening again, and its follow-up issues.
