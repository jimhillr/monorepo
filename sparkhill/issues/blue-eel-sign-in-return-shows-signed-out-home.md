---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

After signing in from **Your account**, a grown-up first lands on the signed-out home page, with **Sign in** still in the left bar, until the app has loaded. On a slow load it looks as if signing in did nothing. They do reach Your account in the end.

Seen on the live site on 2026-12-28 (commit `803c9646`) in a desktop browser with a pretend account: 0.3 and 2.8 seconds in two timed runs with no added delay, and over 4 seconds with the app file (`.wasm`) delayed by 4 seconds. Your account then took up to about 5 seconds more to show the account itself. It first showed up as a browser test that gave up after 5 seconds.

To reproduce: use the mocks in `sparkhill/blue_eel/e2e/learner-session.spec.ts`, delay `**/*.wasm` by 4 seconds with `page.route`, open `/account`, press **Sign in**, and watch the page. The press itself is not lost: the button is disabled until the app loads.

Cause not confirmed. Likely: sign-in returns to `/`, which serves the prerendered signed-out home page, and the app moves on to the page the person came from only once it has loaded. Show that sign-in is finishing instead of the signed-out page while the address carries a sign-in answer, and test it with a delayed app file.
