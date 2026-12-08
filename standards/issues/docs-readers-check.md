---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Catch an undeclared docs reader before nightly CI does. A docs-only change builds only the projects that compile the file in (`include_str!`) or name it on an `# affected-by:` line ([Docs don't build](../docs/mise.md#docs-dont-build)); a test or build that reads a docs file at run time without declaring it is caught only by the nightly run. Add an audit rule (in `chores`) that finds non-comment code naming a path under a project's `docs/` or `issues/`, or its top-level Markdown, in an `fs::read`, `read_to_string`, `join` or mise task `run` line, and fails unless the reading project declares it. Today's runtime readers (design_system contrast.md, sparkhill/tracing letter sheets and scorecard, blueeel and cahokia/cloudflare README.md) are declared by hand.
