---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-21
---

A landing run that moves GitHub's main and stops before it reports (the Worker ran out of time or subrequests) leaves GitHub at a commit the ledger doesn't know. Once the lease runs out, the coordinator's GitHub read calls that main a stray: it stops merges and, live, force-resets GitHub's main to the ledger's, saving the commit on `stray/<sha>` (`restore_stray_main` in [`github_glue.rs`](../merger/src/github_glue.rs)). If the commit was the gate's own landing, GitHub has already shown the change merged, deleted its branch and deployed it, so the reset takes approved code off main and live sites run code main no longer has.

Fix: before planning a restore, read the stray commit (one `GET /git/commits/<sha>`). If its parent is the ledger's main, its committer is the gate and its `Gate-run:` trailer names the last lease the coordinator handed out, adopt it as that lease's landing (as `ADOPT_MAIN` does) and catch the other forge up, instead of rewinding. Anything else stays a stray.

Found in [the 2026-12-21 split](../../operate/docs/incidents/2026-12-21-gate-split-1831.md). Reads before writes (same day) makes the window small: after GitHub's main moves, a run has only GitLab's push and the report left.

Cost now, at 5x and at 100x: none in money; one GitHub read for each stray seen.
