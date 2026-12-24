---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Jim's 2026-12-19 call to fold the management app into Cookbook ([one-app-with-authz](one-app-with-authz.md)) left the requirements and mission behind. `docs/mission.md` still says curators use "a private management app" and the public site's sign-in "goes once the management app works"; [remove-public-sign-in](remove-public-sign-in.md) still plans to remove Cookbook's sign-in, which the one-app plan now reuses for curators; COOK-011 and COOK-012 name "the management app", and `manage-api-live-refuses-strangers` calls the `jimhillr-cookbook-manage.jim-hill-r.workers.dev` host that one-app retires (`cookbook-manage.jimhillr.com/api/me` answers the same 401). Reword COOK-011 and COOK-012 as curator pages in Cookbook, point the cd eval at the host that will stay, rewrite or delete remove-public-sign-in, and propose the mission edit for Jim's review (the mission says changing it needs him). See the [requirements-reality audit](../docs/audits/2026-12-23-cookbook-requirements-reality.md).
