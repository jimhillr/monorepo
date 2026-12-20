---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Add commit-signing certificates to secret management ([forge decision 0010](../../forge/docs/decisions/0010-generated-changes.md) points 4 and 5). (1) Infra Mint generates an Ed25519 SSH CA and an ML-DSA-65 CA and pipes the private keys into `jimhillr-secrets` Worker secrets (never in git or state; Jim approves the run in `infra-credentials`), with rows in standards/docs/secret-rotation.md (yearly). (2) Their public keys go in a `[signing_ca]` table in `standards/reviewers.toml` (lists per algorithm for rotation, plus `revoked_serials`). (3) `POST /sign-cert` takes a caller's two fresh public keys and its service credential, checks an allow list in `secrets/service/` (which service may sign as which principal: `generator:<name>`, `gate:main`), and returns an SSH user certificate and an ML-DSA certificate valid 15 minutes with a logged serial; never returns or stores a private key. Rate-limited like `/mint`, tests in Rust. This is a credential change: label it credential-change.
