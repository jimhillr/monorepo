---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

Build the signature verifier of [forge decision 0010](../docs/decisions/0010-generated-changes.md) (point 6) in place of the fail-closed `ci_gate::generated::check_signatures`: parse each commit's Ed25519 SSH signature (`gpgsig`) and `Jimhillr-Signature: ml-dsa-65` trailer from `pulls/{n}/commits` (`commit.verification.signature` and `payload`, trailer removed from the signed bytes), chain both certificates to `[signing_ca]` in `standards/reviewers.toml`, require principal `generator:<name>`, an unrevoked serial, commit time inside the window and review within 24 hours of its end. Use RustCrypto `ssh-key` and `ml-dsa` (wasm32 check in the reviewer and merger). Then: the merger passes the PR's commits instead of an empty list in `github::auto_review_eligible`; the GitLab side (`gitlab.rs`) runs the same check with a `gitlab` login per generator. Tests with fixture CA keys generated in the test, never committed private keys. Needs the broker issue first: ../../secrets/issues/broker-generator-signing-certs.md
