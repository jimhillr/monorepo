---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Architecture / Phase 0: Format and review"
order: 10
added: 2026-12-07
---

Write luggage's byte-level format and key hierarchy as a public spec with test vectors, in `luggage/docs/spec/`, from sections 1 to 3 of the [architecture plan](../docs/plans/2026-12-architecture.md#1-cubes-definitions-and-tags) and [decision 0003](../docs/decisions/0003-cryptographic-suite.md). Choose the pure-Rust post-quantum crates (RustCrypto `ml-kem`, `ml-dsa`, `x-wing`, or `libcrux`) that build for WebAssembly and record the choice as a risk decision, since [rust-post-quantum.md](../../risk/docs/rust-post-quantum.md) says they are not yet approved. Re-read the X-Wing draft and the HPKE post-quantum work on the IETF datatracker first: the agent sandbox could not reach it on 2026-12-07. Get quotes for an outside cryptographic review and put the cost to Jim (plan question 1). Done when the spec is reviewed and each finding is fixed or filed. Needs Jim to take luggage off hold.
