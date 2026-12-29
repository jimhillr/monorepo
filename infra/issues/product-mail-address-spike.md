---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Each product stands on its own"
order: 45
added: 2026-12-24
---

Give Blue Eel its own privacy address, `privacy+blue-eel@jimhillr.com`, once its own Worker takes mail ([privacy-inbox-as-a-library](../../design_system/issues/privacy-inbox-as-a-library.md)). The trial is done and chose this plus form ([standards decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 3). Left, in one PR: add the address to `routes()` in [`email_routing.rs`](../src/stacks/email_routing.rs), sending to Blue Eel's Worker, and drop its `[[retired]]` entry, `privacy_blue_eel_at_jimhillr_com`, from `standards/resources.toml`. Send a real mail and check SPF, DKIM and DMARC on the answer. Then change `addresses.privacy` in `sparkhill/docs/product.toml`, so pages show it, and add the address, read from that file, under Questions on [Blue Eel's privacy page](../../sparkhill/blue_eel/src/pages/privacy.rs) beside **Ask for help**.
