---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

# Move Rust HTTPS clients off ring to rustls 0.23.48 on aws-lc-rs

Rule 6 in [security.md](../../../standards/docs/security.md#rules), [risk decision 0002](../decisions/0002-post-quantum-cryptography.md) and the Rust Foundation's recommendations ([athenaeum note](../../../athenaeum/resources/security/rust-post-quantum-cryptography.md)) set the floors in [rust-post-quantum.md](../rust-post-quantum.md): rustls 0.23.48 or later on `aws-lc-rs`, no `ring`, ureq 3.6.0 or later, openssl-sys 0.9.110 or later, no native-tls. `chores pqc-deps` lists the gaps (PQC-101 to PQC-106). On 2026-12-07 it found 30 in nine lockfiles: auth_sdk, bear_down, cahokia, cookbook, evals, forge/ci/gate, homer, luggage and pane all have rustls 0.23.46 or 0.23.47 on `ring`; all but evals and forge/ci/gate also pull `quinn-proto` on `ring` (through `reqwest`'s HTTP/3); evals and forge/ci/gate have ureq 3.5.2; cahokia has native-tls; and luggage's `surrealdb` and `surrealdb-core` depend on `ring` directly (gone since luggage dropped SurrealDB on 2026-12-27). For each project: bump rustls to 0.23.48 or later and ureq to 3.6.0 or later, move `reqwest` to 0.13 on its default rustls backend (or its rustls `aws-lc-rs` features), turn on `quinn`'s `rustls-aws-lc-rs` in place of `ring`, drop native-tls, and record as an exception, with its reason, any `ring` use that only a wasm build has or that a crate such as surrealdb can't drop yet. Done: `chores pqc-deps` reports nothing except recorded exceptions, CI is green in each project, and the audit runs it with `--strict`.
