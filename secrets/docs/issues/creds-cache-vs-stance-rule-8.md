---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`chores creds` writes each minted GitHub token to `~/.cache/jimhillr/creds/github.com.json` (mode 0600, reused for 50 minutes), while stance rule 8 says a token is never written to a file. The cache is reasonable for a 1-hour token, so amend rule 8 in `secrets/docs/stance.md` to allow short-lived minted tokens in a 0600 cache that `erase` and `stop` delete, and make `write_cache` reset the mode of a file that already exists. Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#6-chores-creds-caches-tokens-on-disk).
