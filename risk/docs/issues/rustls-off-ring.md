---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-07
---

# Move Rust HTTPS clients off ring to rustls 0.23.48 on aws-lc-rs

Rule 6 in [security.md](../../../standards/docs/security.md#rules) and [risk decision 0002](../decisions/0002-post-quantum-cryptography.md) say rustls runs on `aws-lc-rs` with post-quantum key exchange preferred, not on `ring`. The Rust Foundation's post ([athenaeum note](../../../athenaeum/resources/security/rust-post-quantum-cryptography.md)) adds that rustls 0.23.48 always prefers X25519MLKEM768 and deprecates the `ring` provider. On 2026-12-07 every lockfile with rustls (auth_sdk, bear_down, cahokia, cookbook, evals, forge/ci/gate, homer, luggage, pane) was on 0.23.46 or 0.23.47 and pulled in `ring`; only luggage also had `aws-lc-rs`. For each project: bump rustls to 0.23.48 or later, switch `reqwest` and other clients to their rustls `aws-lc-rs` features, and check with `cargo tree -i ring` that nothing native still pulls `ring` in (Worker and wasm builds use the host's TLS and are exempt). Done: no native build in those projects depends on `ring`, or each remaining use is listed as an exception with its reason, and CI is green.
