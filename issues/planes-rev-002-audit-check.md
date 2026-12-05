---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Build REV-002 from decision 0019 as an audit check in `chores`: fail when a top-level folder is in no plane or in two in `standards/reviewers.toml`, and when a project's `docs/project.toml` `plane` disagrees with it. Today nothing checks it: `forge/ci/gate.py` `plane_of` returns the first plane that lists a folder, so a duplicate is never caught, and a new folder in no plane fails only at its first MR's gate run. Document the rule in `standards/docs/planes.md` ("Where the labels live") and say which file wins. Found by the [planes actor](../standards/docs/audits/2026-11-29-planes-decision-drift.md#7-plane-membership-has-two-sources-and-no-audit-check).
