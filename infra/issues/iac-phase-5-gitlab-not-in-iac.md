---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Infrastructure as code / Phase 5: GitLab"
order: 40
added: 2026-11-28
---

Once the `gitlab` stack exists, the weekly resource sweep (chores sweep, "not in IaC" finding from iac-phase-4) lists GitLab projects and their settings, and reports any project under `jim.hill.r` that the stack doesn't import. New hosts (Forgejo in forge phase 3) follow the same pattern: a stack, a read token for plans, and a sweep listing.
