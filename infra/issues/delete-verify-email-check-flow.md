---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-15
---

Delete the emptied Auth0 Flow `verify_email_check` (`jimhillr verify email: retired`) on or after 2026-12-22. It checked the typed code before the sign-in page switched to Auth0's own verification link (Jim, 2026-12-15), and nothing has called it since. Remove its `BuildFlow` from `infra/src/stacks/auth0_verify_email.rs` and the assertion in `auth0.rs`, add the `[[retired]]` entry in `standards/resources.toml` (retired 2026-12-15, delete_after 2026-12-22), and list the delete in the PR's Attention with the `iac-delete` label.
