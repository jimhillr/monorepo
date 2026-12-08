---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Standing check (Jim, 2026-12-08: "Lets use the highest level possible without building our own, but let's keep a todo to track this and update it to higher levels as soon as possible."). Each time luggage is worked on, and at least every six months once it is off hold, re-check the ladder in [decision 0003](../docs/decisions/0003-cryptographic-suite.md) point 9: is there a higher-level hybrid KEM or signature that a standards body specifies and a maintained Rust crate implements for our targets (first MLKEM1024-P384 from draft-ietf-hpke-pq, then whatever follows, and X-Wing or the HPKE draft becoming an RFC)? If so, add it as a new suite id, make it the default for new objects, re-seal old ones in the background, and record it in the decision and the cryptography inventory. Never write a combiner or KEM ourselves to get there. Keep this issue open; note each check's date and result here.
