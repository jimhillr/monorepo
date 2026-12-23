---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 6: Blue Eel"
order: 60
added: 2026-11-28
---

Serve Blue Eel from a Rust Worker with static assets (the pane PR 759 pattern) in place of Pages, mount feedback/worker at /api/feedback and /api/support with tenant `blue_eel`, and add Ask for help and Send feedback to the practice menu. Never attach a learner's name, progress or tracing. Add SPRK-011 and the SPRK-006 clause (needs-human), their evals and the user guide update; keep the CSP at connect-src 'self'. Mount `feedback_dioxus::FeedbackForm` and `feedback_worker::handle_feedback` (phase 4, see feedback/docs/user/README.md), and add the Playwright tests phase 4 left to the first app that mounts the form: no request until Send and exactly one on Send (FDBK-001), the request body equals the preview (FDBK-002), only same-origin requests under the CSP (FDBK-004), axe, keyboard and 360 px (FDBK-008). Retire the Pages project in standards/resources.toml (needs-human). Mount `feedback_manage` too (phase 5): `handle_staff` in the Worker for Blue Eel's admin, and `SupportInbox` and `FeedbackInbox` in its admin pages, so the admin answers what learners' guardians ask ([guide](../../feedback/docs/user/README.md#add-the-staff-inbox-to-the-products-app)). See [the plan](../../standards/docs/plans/2026-11-user-feedback.md#where-requests-go-the-products-own-origin).
