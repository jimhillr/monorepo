---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-06
---

Jim, 2026-12-06: "on web we should try to use more of the total real estate. I think we are limiting ourselves in width to support mobile, but we should use responsive web design more to have web and mobile both work really well." The page is one 820px column at every size (`main` and `.masthead-inner` in `web/src/style.css`). Design a responsive layout: on wide screens, use the width (for example the scoreboard and goal toggle in a side column beside the ranked games, the games in two columns, and the full schedule's three parts side by side), keep today's single column on phones, and check it at phone, tablet and desktop widths with Playwright screenshots in the PR. Keep the masthead controls on one line on desktop. Mind WEB-3xx layout shift and the prerendered guide in `index.html`, which should take the same layout.
