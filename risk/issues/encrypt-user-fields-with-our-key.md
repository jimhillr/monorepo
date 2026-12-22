---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

Before any product stores sensitive user data in a vendor's store (D1, Durable Objects, KV, R2, Analytics Engine, PostHog), encrypt the sensitive fields in our own code with a key the vendor can't read, so a leaked account token, a vendor insider or a subpoena to the vendor yields only ciphertext. Today every store encrypts at rest with AES-256 under the vendor's own keys ([encryption audit](../docs/audits/2026-12-09-encryption-at-rest-and-in-transit.md)), which covers stolen disks but not anyone who can call the API as us. Use the pattern auth_sdk's sealed grants already use (hybrid ML-KEM-768 and X25519, AES-256-GCM; [risk decision 0002](../docs/decisions/0002-post-quantum-cryptography.md)): one data key per product, the private half only in that product's Worker secret, minted by Infra Mint and rotated by re-minting (security rule 9). Write it as a shared-plane library or an `auth_sdk`/`luggage` feature, decide which fields count as sensitive (anything that identifies a person or their payments, free-text feedback), and record each product's choice in its threat model. Trigger: the first product that writes user data beyond an opaque user ID to a hosted store (standards decision 0021). Done: a decision in risk with cost now, at 5x and 100x, the library with tests, and every product that stores user data using it or listing why not.

First product data key: Infra Mint's `data-key` kind ([runbook](../../standards/docs/runbooks/data-keys.md)) makes `sparkhill-data-key` for Blue Eel's signed consent forms ([sparkhill/issues/blue-eel-consent-forms-own-key.md](../../sparkhill/issues/blue-eel-consent-forms-own-key.md)); the decision this issue asks for names them.
