---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-16
---

When `chores forge mr update <iid> --repo gitlab --ready` takes a GitLab MR out of draft, trigger an MR pipeline (`POST /projects/:id/merge_requests/:iid/pipelines`) if `head_pipeline` is missing or `skipped`. Today `chores creds push` sends `-o ci.skip`, and toggling Draft to Ready on GitLab does not start a pipeline on its own, leaving the MR stuck in `ci_must_pass` with `checks_ok = false` in `forge/merger` (`forge/merger/src/coord_glue.rs`) until someone triggers a pipeline by hand (seen on GitLab MR !127 on 2026-12-16).
