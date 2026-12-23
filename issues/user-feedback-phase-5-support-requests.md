---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "User feedback / Phase 5: support requests"
order: 50
added: 2026-11-28
---

The people half of support requests (option A in [the plan](../standards/docs/plans/2026-11-user-feedback.md#support-options)) is built: `AskForHelp`, `SupportLink` and `MyRequests` in feedback/dioxus, `/api/support` (ask, read, reply) and `sweep_support` in feedback/worker, with the staff writes `support::staff_reply`, `support::close` and `support::inbox` (see [feedback/README.md](../feedback/README.md#support-requests)).

Left: the `feedback/manage` crate with the Feedback and Support inbox pages for decision 0018's management app component, and the staff routes that call those writes behind the product's own staff sign-in (auth_sdk admin role, decision 0006): list feedback and requests by state, open a request, answer it, close it. Then FDBK-010's last accept line ("replies written in the management app appear there") is met, and a product can mount support (Blue Eel phase 6, Bear Down phase 7, Bear Down's getting-help-reach-us).
