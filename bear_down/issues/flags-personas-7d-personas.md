---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 7: Bear Down"
order: 73
added: 2026-12-24
---

Let the admin and testers see Bear Down as someone else, once [the admin's page](flags-personas-7c-admin-page.md) is in. Add `authz/personas.toml` with **New fan** (first visit: no star, no team picked, privacy question not answered) and **Fan of a team** (another team starred, say the Chiefs), and pass them to `flag_service` in `live/src/staff.rs`; route `/api/personas` to `auth_sdk_access_ui::server::handle_personas`; show the Personas page on `/admin` and the shared banner with **Stop** while one is on.

Fans have no account and no rows of their own, so a persona's sample set is only what the browser keeps: hold it in memory for the visit, and never read or write the admin's own star, theme or consent while it is on. Send `x-jimhillr-synthetic` with feedback and exposures, which the Worker already drops. Each persona needs an end-to-end test tagged `@persona:<key>` (PER-006). Leave a sponsor persona until Bear Down shows something to a sponsor.
