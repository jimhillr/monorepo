# secrets user guide

## Who it's for

Jim and any human collaborator.

## Getting started

Read [stance.md](../stance.md) first: it says in one page who makes which secret and where each may live. The [README](../../README.md) links the mission, roadmap and decisions.

## How to

### What you do

- **Make only the bootstrap credentials.** Everything else is minted by automation. The steps are in the runbooks listed in [stance.md](../stance.md#who-makes-what).
- **Approve credential runs.** Today that's the `infra-credentials` GitHub environment. Once secret management's phase 3 lands, it's a passkey tap on pane.
- **Approve or revoke agent sessions.** For cloud environments without a secrets store, open the `/admin/approve` link from `chores creds login` (protected by Cloudflare Access) to issue a 24-hour session token refreshable up to 5 days, and revoke individual sessions at `/admin/sessions` ([browser-approval.md](../runbooks/browser-approval.md)).
- **Rotate what automation can't.** The weekly human issues digest raises each one when it's due ([secret-rotation.md](../../../standards/docs/secret-rotation.md)).

### When a secret leaks

Revoke it at the vendor first, then follow [rotate-a-secret.md](../../../standards/docs/runbooks/rotate-a-secret.md). Once secret management is live, most leaked credentials expire on their own within the hour, but you still rotate the root they came from if it could have been seen.

### Where a job may run

Look up the job's secrets in `secrets.toml`. If any has `shared-compute = false`, the job can't run on Flux or any other compute where someone else holds the disk. In short: `none` and short `read` may, production `write`, `credential` and `minting` never do.

### Products and secret management

Products never call secret management. A product keeps its own runtime secrets as its own Worker secrets, shares none with another product, and only deploy (in the dev plane) asks secret management for credentials to change it.

## Getting help

Open an issue in [secrets/docs/issues](../issues), or ask Claude in the project chat. For a leaked secret, start with [rotate-a-secret.md](../../../standards/docs/runbooks/rotate-a-secret.md).
