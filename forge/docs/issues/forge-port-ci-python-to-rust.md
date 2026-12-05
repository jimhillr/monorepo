---
kind: todo
priority: backlog
tags: [agent-generated]
epic: forge / No Python
order: 10
added: 2026-11-29
---

Port forge/ci/gate.py, forge/ci/audit_scope.py and their tests, plus the inline Python in forge/ci/gitlab/bootstrap.yml and checks.yml, to Rust (QUAL-408, Jim 2026-11-29: "Everything should be rust"). The gate is also in the Rust gate Worker (forge/gate), so the GitHub side already runs there; the GitLab gate job needs a Rust binary built from main. Changing bootstrap.yml takes one paste into jim.hill.r/forge-ci, so prepare and test the whole switch before asking Jim for it. Delete each file and its line in standards/python-files.toml in the same MR.
