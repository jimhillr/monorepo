---
added: 2026-11-29
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Machine identities"
order: 50
---

# Machine identities phase 5: sessions without the built-in GitHub connection

- Plan: [2026-11-machine-identities.md](../plans/2026-11-machine-identities.md) section 6
- Needs: phase 4

- Write the cloud environment setup script (`chores creds clone`) and test it in a fresh session.
- Replace PR activity events: the gate records MR events, and threads read them with `chores forge mr status` on a slow reminder.
- Then hand Jim the [claude-environment-without-connector](human/claude-environment-without-connector.md) task.
