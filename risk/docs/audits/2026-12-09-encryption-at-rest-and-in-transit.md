# Encryption at rest and in transit audit, 2026-12-09

Jim, 2026-12-09: "The nuance here is we should be encrypting everything in
transit and at rest. Are we encrypting everything today?"

This file records the answer on that date: every place our data or our
users' data sits, who encrypts it, with whose key, and the gaps. It is a
dated snapshot, not a list to keep up by hand. The lasting inventory is
the generated cryptography inventory (`chores crypto-inventory`,
[plan](../plans/2026-12-sbom-and-crypto-inventory.md)), whose `[[crypto]]`
entries in each project's threat model will carry the vendor-side facts
below.

## Method

1. The Cloudflare account, read-only: one D1 database
   (`jimhillr-tofu-state`), no KV namespaces, no zones; R2 is not turned on
   ([turn-on-r2.md](../../../standards/docs/runbooks/turn-on-r2.md)).
2. Every `wrangler.toml` in the repo for D1, Durable Objects, KV, R2 and
   Analytics Engine bindings, and the threat models for what each holds.
3. The [vendor register](../../../reliability/docs/vendors.md) for every
   vendor that holds data.
4. Each vendor's published data security page for at-rest encryption, and
   Cloudflare's [post-quantum status by product](https://developers.cloudflare.com/ssl/post-quantum-cryptography/pqc-cloudflare-products/).

## What we found

"Vendor key" means the vendor encrypts and holds the key: it stops a stolen
disk, not anyone who can call the API as us, nor the vendor itself. "Our
key" means only ciphertext ever reaches the vendor.

| Where | What it holds | At rest | In transit |
| --- | --- | --- | --- |
| D1 `jimhillr-tofu-state` | OpenTofu state | AES-256-GCM, vendor key ([D1](https://developers.cloudflare.com/d1/platform/data-security)); the state inside is AES-GCM under **our key**, a passphrase only in GitHub ([tofu_state](../../../tofu_state/README.md)) | TLS |
| Durable Objects (merger coordinator, broker budget) | Gate queue state, token budgets; no user data | AES-256 with LUKS, vendor key ([Durable Objects](https://developers.cloudflare.com/durable-objects/reference/data-security)) | TLS |
| Analytics Engine (telemetry, Bear Down feedback, sponsor funnel) | Events, fans' "Disagree" reasons (masked, about 90 days) | Vendor key | TLS, hybrid post-quantum from browsers |
| Worker secrets, GitHub and GitLab secrets | Credentials | Vendor key (GitHub seals secrets with libsodium) | TLS |
| auth_sdk sealed grants | Who may do what | **Our key**: X-Wing (X25519 with ML-KEM-768) and AES-256-GCM ([auth_sdk decision 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)) | Committed to git |
| GitHub and GitLab repos, `claims` and `feedback-data` branches | Code, issue files, counts | Vendor key; the repo is public, so nothing secret belongs there | TLS or SSH |
| Auth0 | Users' sign-in identities | Vendor key | TLS |
| Stripe (designed, not live) | Payments | Vendor key; card data never touches us | TLS |
| PostHog US (Cookbook) | Product analytics | Vendor key | TLS |
| Cloudflare Pages and Workers on `pages.dev` and `workers.dev` | Our apps | Not applicable | HTTPS only: both are HSTS-preloaded; Cloudflare offers browsers hybrid post-quantum key exchange |
| Netlify (`jimhillr.com`, `www`, `me`, `app`) and Amazon S3 with CloudFront (`blue.eel.education`) | Old sites | Vendor key | TLS, settings outside our IaC ([public-hosts-outside-iac.md](../../../infra/issues/public-hosts-outside-iac.md)) |
| D1 backups | Nothing yet | Designed: age post-quantum under **our key** before upload, then the store's own encryption ([reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)) | TLS |

## Verdict

Everything is encrypted in transit and at rest today. At rest, all but two
things (the OpenTofu state and the sealed grants) rely on the vendor's
keys, which is the industry default and covers stolen disks, but not a
leaked account token or the vendor. In transit, browsers get post-quantum
key exchange from Cloudflare; our own Rust clients don't yet.

## Gaps and where each went

| Gap | Where it went |
| --- | --- |
| No backups are live yet | Built 2026-12-24, [not on yet](../../../reliability/docs/issues/backups-turn-on.md) ([reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)), and the runbook [turn-on-r2.md](../../../standards/docs/runbooks/turn-on-r2.md) |
| Backups and originals share one Cloudflare account | [backups-second-seat.md](../../../reliability/docs/issues/backups-second-seat.md); decision 0004's amendment of 2026-12-09 says how any S3-compatible store joins |
| User data in vendor stores is readable by anyone with our account | New: [encrypt-user-fields-with-our-key.md](../../issues/encrypt-user-fields-with-our-key.md), triggered by the first product that stores user data beyond an opaque ID |
| Rust HTTPS clients use classical TLS (`ring`) | [rustls-off-ring.md](../issues/rustls-off-ring.md) |
| Zone TLS settings (Full strict, minimum TLS, Always Use HTTPS, HSTS) aren't in IaC for when zones move to Cloudflare | New: [zone-tls-settings-in-iac.md](../../../infra/issues/zone-tls-settings-in-iac.md) |
| Old sites on Netlify and CloudFront outside our IaC | [public-hosts-outside-iac.md](../../../infra/issues/public-hosts-outside-iac.md) |
| Vendor-side crypto isn't recorded per project | [crypto-inventory-command.md](../issues/crypto-inventory-command.md) (`[[crypto]]` entries) |
