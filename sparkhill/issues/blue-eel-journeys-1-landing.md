---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel journeys / Phase 1: the landing page"
order: 10
added: 2026-12-20
---

Build the landing page and the guest's invitations of [decision 0008](../docs/decisions/0008-journeys-by-actor.md) items 1, 2 and 10. The home page (`blue_eel/src/pages/home.rs` and its prerender) keeps "Blue Eel" and "Writing made simple!", adds one sentence on what the app does and a letter on the guide lines, and its main button is **Try a letter** on a first visit or **Carry on** with the level reached on a device that has practiced; under it **For grown-ups** says what an account adds for parents and guardians, educators and experts, with **Create a free account**, **Sign in** and **Privacy**. Add the one quiet line for grown-ups when a level ends and the guest left bar's **Grown-ups** link to what an account adds; never over the practice screen. When a learner session ends, say so on the landing page. Reword [SPRK-001](../docs/requirements.md) and its evals in the same PR (a `must` requirement, so Jim approves), update the smoke tests, `llms.txt`, the user guide and the page's title and description, and add the visitor's journey test (item 12): landing page to a first "Great job!" on a phone and a tablet, with no request leaving the origin. No Worker change, so this can run beside the other journeys to-dos.
