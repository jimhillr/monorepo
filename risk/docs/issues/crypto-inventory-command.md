---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "PQC inventory / Phase 2: chores crypto-inventory"
order: 20
added: 2026-12-05
---

# Add chores crypto-inventory and its catalog

Phase 2 of the [SBOM and cryptography inventory plan](../plans/2026-12-sbom-and-crypto-inventory.md). Add `risk/crypto/catalog.toml` (crypto crates and packages, the algorithms they provide by feature or provider, and an algorithm table with verdicts pq, hybrid, sym-ok, sym-weak, classical, broken), the optional `[[crypto]]` table in `docs/threat.toml` for vendor-side cryptography, and `chores crypto-inventory`, which turns the SBOM, a source scan and those entries into a CycloneDX CBOM and a Markdown summary. Done: the first full run is attached to the PR, and each project gap (a `ring` rustls provider, an undeclared RS256 use) becomes one issue file in its project. Needs phase 1.
