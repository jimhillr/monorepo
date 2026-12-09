---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-09
---

About 3,100 of infra's 6,500 measured lines are still uncovered, almost all in `src/tfschema/`: the per-resource template terrars emits whatever `fields` lists (`depends_on`, `set_provider`, `ignore_changes_*`, `set_create_before_destroy`, the `*Ref` structs and their getters), about 130 lines per resource. Either extend `infra/upstream/terrars-generate-trim-fields.patch` so the generator leaves out the parts a config doesn't ask for, or add one table-driven test that exercises that template for every generated resource and checks the JSON it writes, then re-measure against COV-001. Background: [How the generated code is tested](../README.md#how-the-generated-code-is-tested) (Jim, 2026-12-09).
