---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The user guide's "How to read a compile error" says every error prints one line starting `my_lang:` and exits with status 1, but argument mistakes don't: `my_lang run` with no file and `my_lang run add.my 3 x` print clap's `error: ...` block and exit 2, and nine arguments give `my_lang: too many arguments (max 8 supported)`, which the guide doesn't list. Either route clap's errors through the same `my_lang:` line and status 1 (and add the 8-argument message to the guide), or add a short "How to read a usage error" section that shows both forms and says the status is 2. Also fix the grammar of `'main' takes 2 arguments, but 1 were given` ("1 was given") in `src/cli.rs`, its transcript in `tests/cmd/` and the guide. Checked by running each command on 2026-12-05; see the [audit report](../docs/audits/2026-12-05-small_products-user-docs.md).
