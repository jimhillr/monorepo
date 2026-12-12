---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-03 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `check_bumps` in `ci/gate/src/dependabot.rs` reads a Dependabot PR's bumps from its title and body, and `evaluate_dependabot` in `reviewer/src/rules.rs` approves in every plane without reading the commits or the diff. The agent token can push to `dependabot/**` branches and edit any PR's title and body, so one extra commit (a new dependency, a `[patch]` line) is approved as a patch bump. In the reviewer and the gate: require every commit to be authored and committed by `dependabot[bot]` with a signature GitHub verifies, as `evaluate_generated` does for generators; check that only version lines of the named packages change; and never auto-approve a bump under `secrets/`, `forge/`, `infra/`, `tofu_state/`, `pay/` or `sponsor/`. Tests for each refusal. $0; a few more approvals a week for Jim.
