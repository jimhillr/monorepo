---
kind: todo
priority: backlog
tags: [agent-generated]
epic: forge / No Python
order: 10
added: 2026-11-29
---

Delete forge/ci/gate.py and forge/ci/test_gate.py: nothing runs them since forge decision 0012 retired forge-ci's bootstrap and its `jimhillr-gate` job (the merger Worker runs the Rust gate in forge/ci/gate). Port forge/ci/audit_scope.py and its test, plus the inline Python in checks.yml, to Rust (QUAL-408, Jim 2026-11-29: "Everything should be rust"). Delete each file and its line in standards/python-files.toml in the same PR.
