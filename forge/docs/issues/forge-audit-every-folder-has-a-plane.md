---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

The gate fails closed on a top-level folder that is in no plane in standards/reviewers.toml, but nothing checks that before the gate runs. MR !55 added the new operate project, passed every check, got Jim's approval, and then failed only at the gate (2026-11-29 20:35 UTC). A second MR had to add operate to the dev plane, and Jim had to approve it as well. Add an audit check (chores, not a new script) that every top-level folder with a mise.toml, and every config_roots entry, is in exactly one plane, so a new project fails in its own MR's checks instead of at the gate.
