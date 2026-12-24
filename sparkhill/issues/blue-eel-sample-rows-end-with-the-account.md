---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Self-serve deletion (risk 0004)"
order: 37
added: 2026-12-23
---

Delete a tester's sample rows when their account is erased. A persona acts as a sample account named by a hash of the tester's own ID (`sample_sub` in `blue_eel_manage_worker/src/persona.rs`), so what they typed as a persona, such as a note on a letter, stays on sample rows after `src/closing.rs` erases the account. Only the admin and testers have any, and only sample sessions read them.
