---
kind: todo
priority: priority
tags: [agent-generated]
epic: Each product stands on its own
order: 45
added: 2026-12-24
---

Stop sending Blue Eel's privacy questions to another site. Blue Eel's privacy page (`CONTACT` in [`pages/privacy.rs`](../blue_eel/src/pages/privacy.rs)) and the end of its [guide](../docs/user/blue-eel.md) say to use Contact Us on the Spark Hill website, and that button opens Spark Hill's Nextdoor page (`CONTACT_URL` in [`website/src/templates/index.rs`](../website/src/templates/index.rs)). So a guardian asking what we keep about a child has to leave for another product and then a third party. Now: point both at Blue Eel's own **Ask for help**, which needs no email or sign-in and is answered in Blue Eel. Once Blue Eel has its own inbox ([privacy-inbox-as-a-library](../../design_system/issues/privacy-inbox-as-a-library.md)) on an address that has passed its [test mail](../../infra/issues/product-mail-address-spike.md), add that address, read from its identity file. Change the words the prerender test expects in `blue_eel/src/prerender.rs`, and add a test that Blue Eel's privacy page links to no other host. [decision 0055](../../standards/docs/decisions/0055-each-product-stands-on-its-own.md) item 4. Found by the planes actor's decision-drift audit, 2026-12-24.
