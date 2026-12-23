---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Move the entries still in each `docs/threat.toml` to their own files in `docs/risks/` ("One file per entry" in [standards/docs/security.md](../../standards/docs/security.md)). New entries already go there; the old ones still conflict when two PRs edit neighboring lines.

- Add `risk split <project>`: writes each `[[threat]]`, `[[surface]]` and `[[surface.endpoint]]` to its file, keeps its comments, removes it from `docs/threat.toml`, and fails unless both layouts parse to the same model. `reviewed`, `summary`, `notes`, `[[secret]]` and `[auth]` stay.
- Move Spark Hill first (`sparkhill/docs/threat.toml`), once PRs [#1938](https://github.com/jimhillr/monorepo/pull/1938), [#1984](https://github.com/jimhillr/monorepo/pull/1984) and [#1997](https://github.com/jimhillr/monorepo/pull/1997) have landed, then operate, then the rest. Run each when no open PR changes that project's `docs/threat.toml`.
- Keep a PR to about 125 new files: the gate makes about one read per new file and has 250 subrequests a run ([forge/merger](../../forge/merger/README.md)).
- Once every project has moved, make `risk check` fail a `[[threat]]` or `[[surface]]` in `docs/threat.toml`.
- Consider the same for `[[secret]]`, which `infra` and `forge` also append to.
