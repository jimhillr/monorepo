---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Decision 0005 says Chromium projects launch a system browser (`CHROME_PATH`, else `channel: 'chrome'` in CI) and CI installs only Firefox and WebKit. Two places don't: `pane/web/playwright.config.ts` reads a different variable, `PLAYWRIGHT_CHROMIUM_PATH`, and `.github/workflows/pull-request-review-decks.yml` runs `npx playwright install --with-deps chromium` for the demo recorder (decision 0025). `standards/issues/launch-chromium-pixel-5-playwright-projects.md` covers only cookbook and cahokia. Move pane and the demo recorder to `CHROME_PATH` and the runner's Chrome, or record in 0025 why the recorder needs the download. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
