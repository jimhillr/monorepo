# secrets mission

Every job gets only the secret it needs, for only as long as it needs it, and no long-lived secret ever sits where we don't control the disk.

## Why

Jim, 2026-11-28: "So using flux would require a refactor of our secret management design. Can we create a new secrets domain and just document our current stance there and consider what a long term product vision might look like?"

Secrets rules grew one at a time (no secrets in git or state, a second approval for credentials, minting by workflow, rotation). They're spread over AGENTS.md, three repo decisions and two runbooks, and every one assumes GitHub environments hold the values. GitHub's suspension, Flux's third-party disks and the deploy domain's own compute all broke that assumption on the same day. One domain now owns the rules and the path forward.

## Vision (10 years)

A small secret management service we own hands every job a credential that lasts minutes, is scoped to that one job, and is minted only after the job proves who it is. Long-lived root secrets live in exactly one place, Cloudflare Secrets Store now and our own Oxide hardware later, and nothing else ever holds them. Because no runner holds a long-lived secret, any compute can run any job whose short-lived credential we'd accept losing, and the rest runs on hardware we own. Jim approves credential changes with a passkey tap, not a forge setting. Every mint, use and rotation is in an audit log pane can show.

## What success looks like

- `secrets.toml` names every secret, its scope, who may get it and how long a minted copy lives. Values are never in git.
- No forge holds a long-lived vendor token. Forges hold only what they need to call secret management, which is nothing where they issue OIDC tokens.
- Rotation of root secrets is automatic except for the bootstrap few, and a leak is contained by expiry in minutes.
- Flux and other shared compute run every job whose credentials are short-lived and low-value. Jobs needing anything stronger run on Cloudflare or, later, on our own nodes.

## Out of scope

- End users' secrets and data (the risk domain).
- App feature flags and config that aren't secret (feature flags decision 0018, configuration standard).
