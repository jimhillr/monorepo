---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

On a phone (40rem and narrower) the public site's header hides every plain link: `.nav-links a:not(.ds-btn) { display: none; }` in [style.css](../www/assets/style.css). [Jim's own site](../../me/README.md) had the same rule and fixed it on 2026-12-28: the links wrap under the name, the header pushes the page down instead of lying over it, every header link is 44px tall, and a "Skip to content" link comes first ([style.css](../../me/assets/style.css), `no_screen_size_hides_a_header_link` in [site.rs](../../me/tests/site.rs)). Do the same here, with the same test.
