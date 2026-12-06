---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 0: off GitHub Sponsors"
order: 10
added: 2026-12-06
---

Take the GitHub Sponsors link out of every app now, before the portal exists ([plan](../docs/plans/2026-12-sponsorship-portal.md#github-sponsors-wound-down)). Bear Down's footer links https://github.com/sponsors/jimhillr, which breaks "Applications never link to GitHub" and "GitHub is only a forge" in AGENTS.md. In `design_system/dioxus/src/support.rs` remove `SPONSOR_LABEL` ("Sponsor on GitHub") and the GitHub wording in `Support::ask`, so an app with no portal URL says plainly that it doesn't take money yet; set Bear Down's sponsor URL to none and update its `/money` page and user guide. Needs no decision: both rules already stand. $0, under one session.
