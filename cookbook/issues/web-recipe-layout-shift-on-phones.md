---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

On a phone, a recipe page shifts by CLS 0.53 in Lighthouse's mobile run (WEB-303's limit is 0.1, [web.md](../../standards/docs/web.md)); the home page measures 0. The likely cause is in `web/src/main.rs`: `sidebar_visible` starts `true` and a `use_effect` hides the sidebar only after the first render on viewports of 768 px or less, so the page paints with the sidebar and then reflows. Start hidden on narrow screens (decide in CSS with a media query, and let the button only toggle), confirm with Lighthouse that CLS is under 0.1 on `/recipe/100`, and add a Playwright check that the sidebar is hidden on the first frame on a phone. Evidence in the [web actor report](../docs/audits/2026-11-29-web-live-ux.md).
