---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Bear Down is `live`, but its guide's Getting help says only "tell the person who shared bear_down with you" for anything that isn't a verdict, so a fan with a broken page or a privacy question has no way to reach us. That misses [PH-306](../../standards/docs/product-lifecycle.md) ("says how people reach us") and the G11 support gate. Found by [the user-docs audit](../docs/audits/2026-12-19-bear_down-user-docs.md).

Jim (2026-12-22): wait for support requests, then add them to Bear Down and name them in Getting help. Don't publish a contact email or present the Disagree form as the way to reach us meanwhile.

[Support requests](../../feedback/README.md#support-requests) are built, and Blue Eel has them since 2026-12-24 (`sparkhill/blue_eel_manage_worker/src/help_desk.rs`). What Bear Down still lacks is somewhere to answer them: the staff inbox sits in the product's own admin area ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) items 7 and 8), which needs the admin's sign-in and page from [flags and personas](flags-personas-7-bear-down.md). Once that page is there: mount `/api/support` and the inbox in the live Worker, add **Ask for help** to the app, and name it in Getting help.
