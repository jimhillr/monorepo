---
kind: fix
priority: backlog
tags: [agent-generated]
epic: "Side-effect guards / Phase 3: build-time code contained"
order: 30
added: 2026-12-19
---

Other workflows compile Rust while they hold a stored secret. Build each tool in a step with no secrets, then run the built binary (never `cargo run`) where the secret is set, and delete its line in [`standards/secret-builds.toml`](../../standards/secret-builds.toml): the **Mint** step of [infra-mint.yml](../../.github/workflows/infra-mint.yml) (`cargo run -- mint run` with the infra-credentials tokens; a credential workflow, so the PR is `needs-human`), the `release:android` step of [nightly-downloads.yml](../../.github/workflows/nightly-downloads.yml) (the Android keystore is set while cargo-apk builds; sign in a later step instead), and the plan, apply and drift jobs of [infra-plan.yml](../../.github/workflows/infra-plan.yml), [infra-apply.yml](../../.github/workflows/infra-apply.yml) and [infra-drift.yml](../../.github/workflows/infra-drift.yml), whose `infra/scripts/tofu.sh` runs `cargo run` with the infra tokens in the job env. SEC-009 (`chores secret-builds`) cannot see that last one because the build is inside a script; once it is fixed, make tofu.sh run a prebuilt binary. Layer 3 of the [side-effect guards plan](../docs/plans/2026-12-side-effect-guards.md#layer-3-build-time-code-cant-reach-secrets-deploy-split-sandbox).
