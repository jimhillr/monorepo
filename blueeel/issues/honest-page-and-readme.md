---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Make the `blueeel` page and README say what ships. The README's About and Features list interactive lessons, phonological awareness training, comprehension strategies, fluency and vocabulary activities as things the app "offers", and the page's What We Do says "Our platform offers interactive lessons, personalized learning paths, and engaging activities". None of that exists: the app is one static page and its lesson cards don't open anything (its own user guide says so). The footer says "© 2024 Blue Eel Education. All Rights Reserved.", a year and company name no other file backs (Blue Eel's live app footer says "© 2020"). Reword both to "coming" or to what the page does, and fix `CONTRIBUTING.md`, which says `mise install` brings Dioxus CLI 0.7.2 when `mise.toml` pins 0.6. Do it as part of whichever option `decide-blueeel-future.md` lands, or before any deploy. [report](../docs/audits/2026-11-29-blueeel-requirements-reality.md).
