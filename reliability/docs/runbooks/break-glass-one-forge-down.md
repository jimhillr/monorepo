# Break-glass: one forge is down

Part of the [break-glass disaster recovery plan](../plans/2026-12-break-glass-dr.md), procedure 5.

- **Who:** the incident commander thread; Jim only answers questions.
- **When:** GitHub or GitLab refuses or fails us: an outage, a suspension, a quota error, a revoked token ([incident response](../../../operate/docs/runbooks/incident-response.md), "Open").
- **Cost:** $0 while the other forge's free minutes last. **Permissions:** none new. **Secrets:** none.

The rehearsal is [drill 0001](../drills/0001-gitlab-outage.md) (lose GitLab).

## Steps

1. **Open the incident** and stop every write to the forge that's down: no retries, no pushes, no API calls (write budgets in AGENTS.md).
2. **Let the gate route around it.** The coordinator marks a forge down after 3 failed reads in 5 minutes and leaves it out of each landing ([merger README](../../../forge/merger/README.md)); changes are reviewed and land on the forge that is up. Nothing needs a hand step while that holds.
3. **Deploys:** they run from GitHub Actions only today.
   - GitLab down: nothing changes.
   - GitHub down: nothing deploys from main until it is back. A site that must change now is rolled back in the Cloudflare dashboard ([deploy break-glass](../../../deploy/docs/runbooks/break-glass-deploy.md)); a new commit can't go live until GitHub is back or deploy phase 2 runs deploys elsewhere ([multi-forge deploys](../../../deploy/docs/plans/2026-11-multi-forge-deploys.md)).
4. **When it's back:** the gate catches it up to the ledger's main with a fast-forward, no force. Verify both mains are the same SHA.

## Back to normal

- Both mains equal, and the gate lands on both forges again.
- Any deploy held while GitHub was down has run from main.
- If the forge stays down for more than a day, the incident decides with Jim whether to move work to the other forge's PRs.
