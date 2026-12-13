---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Move the infra Cloudflare tokens off the legacy Workers Scripts permission groups onto Workers roles ([Workers roles and permissions](https://developers.cloudflare.com/workers/authorization/workers/); Cloudflare marks Workers Scripts legacy, no deprecation date yet). `CF_READ_PERMS` in [mint.sh](../scripts/mint.sh) has Workers Scripts Read, which maps to Content Read-Only and so can read every Worker's code; plans only need settings, so use Metadata Read-Only at the Workers product scope (plus Zone Workers Routes Read if a custom domain read needs it). `CF_APPLY_PERMS` and the credentials token in [tofu.sh](../scripts/tofu.sh) have Workers Scripts Write: use Editor at the Workers product scope plus Zone > Workers Routes Write on the zones, which custom domains need. Check the exact permission group names against the live `permission_groups` API first (mint.sh fails on a wrong name), update [mint_sh.test.sh](../tests/mint_sh.test.sh), `tofu_sh.test.sh` and the `standards/settings.toml` expectations, and confirm a plan and an apply still pass after Jim's Infra Mint run. Also consider the deploy token (`CF_DEPLOY_PERMS`, Workers Scripts Write) for Editor. Found on 2026-12-12 when Jim added Workers Scripts Read to `jimhillr-infra-read` by hand to unblock [#1472](https://github.com/jimhillr/monorepo/pull/1472).
