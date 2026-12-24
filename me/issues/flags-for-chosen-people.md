---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Flags and personas / Phase 8: the personal site"
order: 80
added: 2026-12-23
---

Let chosen people, such as Jim, see the personal site's unreleased parts on the live site ([decision 0018, amendment of 2026-12-23](../../standards/docs/decisions/0018-feature-flags.md#amendment-every-flag-can-be-on-for-chosen-people-jim-2026-12-23)). Today the sponsor parts are a build-time switch (`Features` in `src/lib.rs`), so nobody can preview them live. After the site moves to Workers ([edge flags phase 2](../../standards/issues/edge-flags-2-personal-site.md)), give it the edge sign-in and per-user flags the same way as www.jimhillr.com ([phase 6](../../jimhillr/issues/flags-personas-6-www-off-preview.md)), in place of `/preview`.
