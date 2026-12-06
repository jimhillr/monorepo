---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

A top-level project's `http` evals run in every sub-project's cd job against that job's own `DEPLOY_URL` (`evals/cli/src/run.rs` `collect`: "the job that has the deploy URL runs it"). sparkhill has two deploys, so each push that deploys the Perseus website (`sparkhill/cloudflare`, `jimhillr-sparkhill.pages.dev`) also runs all 9 Blue Eel http evals against the website: 16 of 37 cd runs since 2026-11-27 failed every one (e.g. run 46271289181, "body (1321 bytes) doesn't contain `<div id="main">`"). That keeps SPRK-001 to SPRK-007 at-risk in `verdicts.json` ("failed 3 of its last 7 cd runs") although Blue Eel itself passed every time, and `--fail-on-must` fails the website's deploy job. Fix: give `http` evals an optional `deploy` field (the sub-project folder whose `DEPLOY_URL` they use, `webapp_cloudflare`) that the engine matches against the running project, add an EVL rule that a top-level project with more than one `DEPLOY_URL` must set it, and set it in `sparkhill/evals.toml`. Then the false failures age out of the last 7 runs. Found by the requirements actor ([report](../../sparkhill/docs/audits/2026-11-29-requirements-requirements-reality.md)).
