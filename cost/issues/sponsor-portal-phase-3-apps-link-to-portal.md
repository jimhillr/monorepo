---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Sponsorship portal / Phase 3: apps adopt it"
order: 10
added: 2026-12-06
---

Once the portal is live, point every deployed app and CLI at it ([plan](../docs/plans/2026-12-sponsorship-portal.md#attribution-without-tracking)): `design_system_dioxus::Support` builds `https://sponsor.jimhillr.com/<app>?from=<placement>` from a closed placement enum (footer, banner, money-page, cli), `FundingBanner` and `SupportNote` use it, each app's `/money` page shrinks to the promise and a link, and CLIs print the link with `from=cli`. Update each app's user guide. $0, about one session.
