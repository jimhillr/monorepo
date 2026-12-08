---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Grants in the repo / Phase 2: sealed grants"
order: 20
added: 2026-12-07
---

Seal and open grant files: X-Wing (X25519 + ML-KEM-768) wraps a one-time AES-256-GCM key, the subject padded to 256 bytes, product name and format version as associated data. Confirm the RustCrypto crates are maintained, add their uses to the cryptography inventory, add `chores authz seal|open|check` and audit rules for handle shape (no personal meaning) and grant paths needing the credential reviewer in standards/reviewers.toml. Design: [auth_sdk decision 0001](../docs/decisions/0001-roles-in-the-repo-sealed-grants.md) items 3, 4 and 8.
