---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "PQC inventory / Phase 1: chores sbom"
order: 10
added: 2026-12-05
---

# Add chores sbom for Cargo and npm lockfiles

Phase 1 of the [SBOM and cryptography inventory plan](../plans/2026-12-sbom-and-crypto-inventory.md) ([risk decision 0002](../decisions/0002-post-quantum-cryptography.md)). Add a `chores sbom` command that reads a project's `Cargo.lock` and `package-lock.json` files (no network, no build) and writes a CycloneDX 1.6 JSON bill of materials with purls, versions, sources, checksums and the dependency graph, plus a `--summary` Markdown view. Done: tests on fixture lockfiles, `c sbom --all` runs over the repo in seconds, and chores/README.md documents it. Start only after Jim accepts decision 0002.
