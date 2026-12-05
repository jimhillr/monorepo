---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

Infra Apply's `apply-credentials` job runs in the `infra-credentials` environment and reads `TOFU_STATE_WRITE_PASSWORD` as `TF_HTTP_PASSWORD` ([infra-apply.yml](../../.github/workflows/infra-apply.yml)), but [mint.sh](../scripts/mint.sh) writes that secret only to `infra`. So every credential apply stops with "auth0 (credentials) is not set up yet; missing: TF_HTTP_PASSWORD" (run [47233849407](https://github.com/jimhillr/monorepo/actions/runs/47233849407), Dec 4, for [#1121](https://github.com/jimhillr/monorepo/pull/1121)'s Auth0 resources). Have Infra Mint write `TOFU_STATE_WRITE_PASSWORD` to both `infra` and `infra-credentials` (one value, two places), update the WHERE table, [secret-rotation.md](../../standards/docs/secret-rotation.md), [tofu-state-passwords.md](../../standards/docs/runbooks/tofu-state-passwords.md) and [infra/README.md](../README.md), and add a workflow test that every secret a job reads exists in its environment. A GitHub secret is write-only, so Jim can't copy the value by hand; after this lands he runs Infra Mint with rotate `TOFU_STATE_WRITE_PASSWORD` ([human task](../../issues/human/assign-cookbook-manager-role.md)). Touches minting paths, so Jim reviews it.
