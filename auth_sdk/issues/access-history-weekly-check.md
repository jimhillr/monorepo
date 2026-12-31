---
kind: todo
priority: backlog
tags: [agent-generated]
epic: One access pattern
order: 25
added: 2026-12-09
---

Check every app's access history each week, as [auth_sdk decision 0002](../docs/decisions/0002-one-admin-appoints-access-levels.md) item 5 says ("the weekly digest checks"). `Access::verify_history` (`auth_sdk/authz/src/access/`) finds a row edited or removed in the middle, but deleting the newest rows past the triggers (with the database's deploy token) leaves a shorter chain that still verifies. So the check reads each `<tenant>_access_history` read-only, runs `chain::verify` from its start (`<tenant>_history_starts`, in an app that ends rows three years old), and compares the newest id and hash with the head it recorded last week (a file in the repo, such as `<project>/docs/access-history-head.toml`, holding only the id and hash, never a sub), reporting a break or a shorter chain to Jim in the human issues digest. Needs a read-only D1 token for the check and its runbook (a credential, Jim's approval), and an app with access tables live (Blue Eel or Cookbook) before it has anything to read.

The same check covers the flags history (`<tenant>_flag_history`, `flags::verify` and its own recorded head) and reports counts, never names ([decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md) item 9): flags in `some`, per-user settings with no end date, and personas turned on that week, all readable from the flag tables with the same read-only token.
