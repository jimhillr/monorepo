---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

Bear Down got a responsive wide layout on 2026-12-06 (Jim: "use more of the total real estate ... use responsive web design more to have web and mobile both work really well"): an 820px column on phones and tablets, a side column beside the main one from 1024px (page width 1280px) and 1480px from 1440px, set in `bear_down/web/src/style.css` under "Wide screens". Other stadium-theme apps (cookbook, pane, cahokia) still cap their pages at one narrow column. Lift the pattern into the design system: a page-width token per breakpoint, a `.ds-page` container the masthead and main share, and a `.ds-split` side/main grid that keeps DOM order, so each app gets the same breakpoints. Also note that `.ds-hero` sets its own padding and wins over an app rule of the same specificity when the theme stylesheet loads later (Bear Down needed `.ds-hero.bears`); document or fix that load order. Then switch Bear Down to the shared classes.
