---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 80
added: 2026-12-21
---

Delete the `us.posthog.com` exception in [egress.toml](../ci/egress.toml) once [jobs-free-tier-usage](../../operate/issues/jobs-free-tier-usage.md) moves the PostHog billing read to the job engine, so no runner may reach PostHog at all ([forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md) point 3). Done when the exception is gone and no workflow calls PostHog.
