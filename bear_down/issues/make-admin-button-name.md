---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 7: Bear Down"
order: 74
added: 2026-12-28
---

On the shared People and access page, the **Make admin** button is announced as "Make ana@example.com an admin", so someone using voice control can't press it by saying the words they see (WCAG 2.5.3, found by axe on 2026-12-28). In `auth_sdk/access_ui/src/ui/people.rs` start its `aria-label` with the button's own words, such as "Make admin: ana@example.com", check the page's other labels the same way, then drop the exclusion in `admin/tests/admin.spec.ts`.
