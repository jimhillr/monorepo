# secrets user guide

This is for Jim and any human collaborator.

## What you do

- **Make only the bootstrap credentials.** Everything else is minted by automation. The steps are in the runbooks listed in [stance.md](../stance.md#who-makes-what).
- **Approve credential runs.** Today that's the `infra-credentials` GitHub environment. Once the broker's phase 3 lands, it's a passkey tap on pane.
- **Rotate what automation can't.** The weekly human issues digest raises each one when it's due ([secret-rotation.md](../../../standards/docs/secret-rotation.md)).

## When a secret leaks

Revoke it at the vendor first, then follow [rotate-a-secret.md](../../../standards/docs/runbooks/rotate-a-secret.md). Once the broker is live, most leaked credentials expire on their own within the hour, but you still rotate the root they came from if it could have been seen.

## Where a job may run

Look up the job's secrets in `secrets.toml`. If any has `shared-compute = false`, the job can't run on Flux or any other compute where someone else holds the disk. In short: `none` and short `read` may, production `write`, `credential` and `minting` never do.

## Products and the broker

Products never call the broker. A product keeps its own runtime secrets as its own Worker secrets, shares none with another product, and only deploy (in the dev plane) asks the broker for credentials to change it.
