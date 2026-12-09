---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Auth0 exit path
order: 10
added: 2026-12-09
---

Serve sign-in on our own name, `account.jimhillr.com`, as the Auth0 custom domain, before passkeys are turned on. A passkey only works on the domain it was made for, so passkeys made on `dev-jdadpn4pckxevrv5.us.auth0.com` are lost on any move off Auth0, and a move to the backup vendor ([decision 0004](../docs/decisions/0004-backup-sign-in-vendor.md)) keeps the same address only if the address is ours ([export runbook](../docs/runbooks/auth0-user-export.md#passkeys)). Check whether Auth0's free plan allows a custom domain and its cost (the [infra guide](../../infra/docs/auth0-user-pool.md) notes it needs Jim's call), then the DNS record in `infra`, the Auth0 custom domain resource, and each product's `AUTH0_DOMAIN` and CSP `connect-src`. Run the name check ([standards/docs/name-check.md](../../standards/docs/name-check.md)) on the subdomain. Needs Jim's sign-off before any live change.
