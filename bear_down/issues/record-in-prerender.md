---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Prediction model
order: 45
added: 2026-12-13
---

Put the page's "How accurate is this?" section (BEAR-016, `web/src/accuracy.rs`) into the plain HTML `bear_down page` writes into index.html, and a line about the published record into llms.txt, so it reads before the app runs, with JavaScript off and for agents (WEB-201). `bear_down page` would take `--record web/public/record.json` (the deploy writes it just before). The llms.txt summary still leans on "from 100,000 simulated seasons" ([page.rs](../cli/src/page.rs)); add how accurate the odds have been. [Requirements](../docs/requirements.md#bear-016-the-odds-are-calibrated-and-the-record-is-shown).
