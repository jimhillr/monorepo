---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 20
added: 2026-12-24
---

Rewrite the automatic answer in [`privacy_inbox/src/reply.rs`](../privacy_inbox/src/reply.rs) as [risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 2 says: a line for each right (see, copy, correct, delete, stop) with where its button is; one sentence on why we point to the app ("An email can't show us that an account is yours. Signing in does."); one line on reaching a person by replying, for anyone who can't sign in, has no account, writes about a child or for someone else, or would rather we did it; the link to `jimhillr.com/privacy/help` once [the help page](privacy-help-page.md) is live; and the date 28 days out. Drop "you don't need to do anything more: we will answer" for seeing and copying. Build the list from the apps' `[rights]` tables once [the check](../../chores/issues/privacy-rights-table-check.md) lands; until then name Blue Eel's buttons and say the other apps keep nothing for an account. Plain ASCII, lines under 78 characters, as today.
