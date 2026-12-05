---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`cost check` and `threat check` each spend 2 to 3 seconds of CPU on every commit and push (measured 2026-11-29: cost 2.9 s, threat 2.1 s warm, almost all user time; a full `--release` build of cost still takes 1.9 s, so opt-level is not the cause). Both run `cost_model::detectors::Detectors::detect` (`cost/model/src/detectors.rs:358`), which for every line of every tracked file formats a `path:line` string, runs the URL regex, then loops over every detector and its regexes one line at a time. Scan each file once with a `RegexSet` (and the URL regex over the whole text, mapping offsets to lines only for hits), skip exempt detectors per file rather than per line, and build `at` only on a hit. Done when both checks take under 0.5 s warm on the repo, with the detector tests unchanged. Together they are about a quarter of `mise run //:audit` (19.5 s here). Evidence: [tooling pattern-drift report](../../standards/docs/audits/2026-11-29-tooling-pattern-drift.md), finding 2.
