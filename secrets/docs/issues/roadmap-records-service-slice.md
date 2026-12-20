---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The roadmap and issues don't show what shipped. Secret management's agent-session slice (phase 2, plan 4.8) is live for GitHub, ahead of phase 0's `secrets.toml` and phase 1's OIDC token exchange, while `secrets/docs/project.toml` still says `status = "phase-0"`, `secrets/README.md` says secret management "will be" a service, and `secrets-phase-2-agent-sessions.md` reads as unstarted. Record the slice in the roadmap with its gate, cut that issue down to what's left (GitLab mints, session-end revoke, the network-secret header in MR !72), and say whether phase 0's lint gates further secrets work. Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#8-the-roadmap-doesnt-show-the-live-slice).
