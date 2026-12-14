---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 2: management pages, banner and tester level"
order: 20
added: 2026-12-14
---

Add the **Flags** and **Personas** pages to `auth_sdk/access_ui`, so every management app gets them, as [decision 0007](../docs/decisions/0007-per-user-flags-and-personas.md) items 1, 5 and 9 say: each declared flag in plain language with its state for everyone and the people with their own setting; set or clear one person's choice, picked from people the app already knows, with a required why and an optional end date; the history. Add the `tester` level that every app has beside `admin` (added by the library, never in `levels.toml`), granted on the People and access page. A persona switcher for admins and testers (in the management app and as a shared component for the product app's account menu), turning a persona on for your own account only, and a banner component in `design_system` naming the persona with a Stop button, shown on every page while one is on; persona sessions send `x-jimhillr-synthetic`. Report counts (flags in `some`, per-user settings with no end date, personas used) in the weekly [access-history check](access-history-weekly-check.md). Update the access_ui threat model, evals and the admin user guide. Needs phase 1.
