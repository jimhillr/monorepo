---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

AR-01 in the [adversarial review](../../docs/reviews/2026-12-12-adversarial-review/deck.md). `.github/workflows/gate-land.yml` downloads `chores-x86_64-linux` from a GitHub Release and checks it only against a `.sha256` from the same release, then runs it with the push token for `main` and `GITLAB_GATE_PUSH_TOKEN`. Make the workflow the trust anchor: `tools-chores.yml` attests each build, and `gate-land.yml`, `all-free-tier-usage.yml` and `all-licenses.yml` verify the attestation names `tools-chores.yml` on `refs/heads/main` before running the binary. Until that lands, build `chores` in the gate job from the commit it checked out. Then make [decision 0006](../docs/decisions/0006-prebuilt-ci-tools.md) point 5 and the implementation agree. Needs [the tag ruleset](../../infra/issues/release-tags-and-assets-unprotected.md) as well, not instead. $0; about 3 more minutes per landing run while it builds.
