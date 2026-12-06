# Break-glass: rewind main or repair a forge's main by hand

Part of the [break-glass disaster recovery plan](../plans/2026-12-break-glass-dr.md), procedure 4.

- **Who:** Jim only. Agents never force-push main, and never hold a token that can.
- **When:** a commit on a forge's main must not stay there (a secret, unreviewed code, a broken history), or the forges' mains have diverged so neither is a fast-forward of the other. If keeping the commit is acceptable, adopt it instead ([procedure 1](break-glass-gate-stopped.md)); a secret is rotated first either way (secrets/AGENTS.md), since a rewind doesn't unpublish it.
- **Cost:** $0. **Permissions:** Jim's own account with the ruleset bypass on GitHub, and Owner on GitLab to allow a force-push on `main` for a minute. **Secrets:** none new.

Not yet rehearsed: this procedure is in the drill list in the [plan](../plans/2026-12-break-glass-dr.md#drills).

## Steps

1. **Open the incident** (SEV1 if end users' data or a secret is exposed, else SEV2) by the [incident response runbook](../../../operate/docs/runbooks/incident-response.md).
2. **Stop the gate landing:** a stop is already in place when a forge's main is unknown. If not, the merger's `COORD_LIVE` set to `"0"` in the Cloudflare dashboard (Workers > `jimhillr-forge-merger` > Settings > Variables) stops leases at once; write the time in the record.
3. **Write down the target:** the commit both mains should hold, normally the ledger's main from `GET /v1/coordinator`, and each forge's current main.
4. **GitHub:** with the target known, Jim moves main in one call from his own session (`gh api -X PATCH repos/jimhillr/monorepo/git/refs/heads/main -f sha=<target> -F force=true`), which the ruleset allows only for its bypass list.
5. **GitLab:** in Settings > Repository > Protected branches, Jim allows force-push on `main`, pushes or resets it to the target the same way, and turns force-push off again at once.
6. **Restart the gate:** set `COORD_LIVE` back to `"1"`, or, if the ledger itself must move, adopt the target by [procedure 1](break-glass-gate-stopped.md).
7. **Verify:** both forges' `main` are the target SHA; `GET /v1/coordinator` shows no stop; the next approved PR lands.

## Back to normal

- Both mains equal, force-push off on both forges, `COORD_LIVE` is `"1"`.
- Any deploy of the removed commit is replaced: run Push Main CI/CD with no inputs, or deploy each affected project from main.
- The incident record lists the old and new SHAs of each forge, and every PR built on the removed commit is rebased.
