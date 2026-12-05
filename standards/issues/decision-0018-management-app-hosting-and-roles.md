---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The cookbook management app (GitLab MRs !42 to !44 and !49) is being built differently from decision 0018: item 4 says each management app is a Dioxus app on its own Pages project `jimhillr-<project>-manage` built from a shared `manage_ui` crate, but cookbook's is served as Workers static assets by `jimhillr-cookbook-manage` (the pane pattern), with no `manage_ui`; item 6 says Jim assigns manager roles in the Auth0 dashboard by a runbook, but Jim said on 2026-11-29 he wants no manual Auth0 setup, so !49 assigns curator roles as IaC by opaque Auth0 user id, and `cookbook/issues/manage-auth0-curator-role.md` still asks for the dashboard runbook. Write a dated amendment to 0018 (Workers static assets allowed, roles by opaque id in IaC, no personal data in git) or a cookbook decision that says why it differs, and fix the issue file to match. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
