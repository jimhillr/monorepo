---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Let a web app in `infra` name its Pages project by a resource ID ([NAM-202](../../standards/docs/name-mutability.md)). `WebApp::new` in [infra/src/constructs.rs](../src/constructs.rs) always derives `jimhillr-{project}`, so the first Pages project made under the new rule (named `jhr-sv-p1-<id>` from `chores resource-id new`) would get the wrong `pages.dev` host, origins and Auth0 callback URLs. Add a builder that takes the Pages project name (or reads it from the project's `wrangler.toml`, the one place NAM-204 allows the ID), and test that the hosts follow it. `chores name-mutability` already lets the ID through the audit.
