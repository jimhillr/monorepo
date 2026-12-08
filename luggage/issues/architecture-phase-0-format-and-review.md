---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Architecture / Phase 0: Format and review"
order: 10
added: 2026-12-07
---

Write luggage's byte-level format and key hierarchy as a public spec with test vectors, in `luggage/docs/spec/`, from sections 1 to 3 of the [architecture plan](../docs/plans/2026-12-architecture.md#1-cubes-definitions-and-tags) and [decision 0003](../docs/decisions/0003-cryptographic-suite.md). Choose the pure-Rust post-quantum crates (RustCrypto `ml-kem`, `ml-dsa`, `x-wing`, or `libcrux`) that build for WebAssembly and record the choice as a risk decision, since [rust-post-quantum.md](../../risk/docs/rust-post-quantum.md) says they are not yet approved. Pick the level by decision 0003 point 9 (Jim, 2026-12-08): the highest hybrid that a standards body specifies and a maintained Rust crate implements, never one we build, which means MLKEM1024-P384 from draft-ietf-hpke-pq if such a crate exists and X-Wing if not. Re-read both drafts on the IETF datatracker first: the agent sandbox could not reach it on 2026-12-07. Open the free public review Jim chose (plan question 1): publish the spec and test vectors, draft the call for review for Jim to post, put luggage in scope of the bug bounty, write the stand-alone reader from the spec alone, and fuzz the sealing code. Done when the review has been open 60 days and each finding is fixed or filed. Cleared to build at low priority (Jim, 2026-12-08).
