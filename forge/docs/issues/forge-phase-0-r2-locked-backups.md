---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Phase 0"
order: 0
---

# Phase 0: design locked R2 backups

Design the nightly age-encrypted forge dump into an R2 bucket with a bucket lock:
- 30-day locked dailies and 1-year locked weeklies, with a lifecycle rule to delete them afterwards;
- a put-only token;
- a 26-hour missing-backup alert and a weekly restore drill.

Measure the real dump size and update the cost table in decision 0002. Jim approved R2 in place of the GitLab registry backup on 2026-11-28.
