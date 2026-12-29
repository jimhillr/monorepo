---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-24
---

Say the result of a tracing out loud, and keep the keyboard's place while practicing. After **Done**, the card changes to "Try again!" or "Great job!" with no live region, so a screen reader says nothing: a grown-up who can't see the screen well can't tell whether the learner got it right. None of the practice pages has one. And **Start** and **I'm Ready to Try** each vanish when pressed, which drops focus to the top of the page. Give the card's line (`feedback` in [practice.rs](../blue_eel/src/components/practice.rs)) `role="status"`, present from the first paint so its first change is spoken, and move focus to the button that takes the pressed one's place. [Pull request 2155](https://github.com/jimhillr/monorepo/pull/2155) rewrote that line and the Done button and added neither (read again on 2026-12-28). Test both in Playwright with the keyboard. Found by [the live UX audit](../docs/audits/2026-12-24-web-live-ux.md).
