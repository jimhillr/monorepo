---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "One access pattern / Phase 2c: Tell the admin outside the app"
order: 26
added: 2026-12-12
---

When someone presses **Request access** on a management app's "no access" page, the admin learns of it only inside the app: the "N people are asking for access" notice and the count on the People and access tab ([plan](../docs/plans/2026-12-request-access-button.md), AUTH-005). If Jim wants to hear about a request without opening the app, add one short email per request to the app's admin, with no link to a forge and no account ID ("Someone asked for access to Blue Eel's management app; open People and access to answer"). Price it first: Cloudflare Email Routing's `send_email` binding sends free to a verified destination address, so it needs no new vendor, but the address is a setting made by hand (`standards/settings.toml`) and a Worker binding through `infra`. Cap it at one email per requester per day so a stranger can't flood the admin's inbox. Ask Jim before building: his ask said "ideally within the management app", which the in-app notice already does.
