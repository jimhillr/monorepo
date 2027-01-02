---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 22
added: 2026-12-24
---

Phase 1 of [deploy decision 0005](../docs/decisions/0005-safe-to-deliver.md), items 1 and 2, for the apps after Blue Eel. Blue Eel has both parts since 2027-01-01 ([how](../../sparkhill/blue_eel_cloudflare/README.md)): its release runs `chores carry-files`, which puts the live build's hashed files beside the new ones, and its page runs `public/load-again.js`, which asks again for a part that doesn't come and reloads a page that is too old.

First check Blue Eel on two real deploys: the second one's `/build-files.txt` has `carried` lines, each of those files answers 200, and its browser tests pass the first time. The first deploy has nothing to carry.

Then give the same to Cookbook, Bear Down, Cahokia and Cued, whose files `dx bundle` names the same way:

- Run `carry-files` in each release. Blue Eel's release builds `chores` anyway; these don't, so use the prebuilt `chores` (`.github/actions/prebuilt-clis`) rather than compile it in each deploy: Jim wants deploys no longer than they are (2026-12-31).
- Clear the earlier output before the build, as Blue Eel's release does: `dx bundle` adds to what an earlier build left in `target/dx` and `dist`, CI's cache brings `target` back, and the list would name old files as the new build's own.
- Move `load-again.js` to `design_system/js/`, with each app holding a copy a test compares, as `runway.css` is shared. Each app names its own storage key. Style sheets with hashed names come through a `<link>`, which the script doesn't ask for again yet.
- pane is behind Cloudflare Access, so its release can't read its live files without a sign-in. Spark Hill's website, me, www and the sponsor portal don't use `dx bundle`: check what each names by its contents first.

Done when each of those apps has both, or a line here says why it doesn't need them.
