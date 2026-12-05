---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "PQC inventory / Phase 3: the ratchet"
order: 30
added: 2026-12-05
---

# Add the PQC ratchet checks to the audit

Phase 3 of the [SBOM and cryptography inventory plan](../plans/2026-12-sbom-and-crypto-inventory.md). Generate `risk/crypto/baseline.toml` from the first inventory run, and add PQC-001 to PQC-004 (classical uses above baseline, broken algorithms, stale or reasonless exceptions, unknown crypto crates) to `//:audit` through `chores crypto-inventory --check`, as warnings except PQC-002. Add a weekly workflow run that uploads every project's SBOM and CBOM as an artifact. Needs phase 2.
