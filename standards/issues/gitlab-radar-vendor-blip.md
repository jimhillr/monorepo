---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

GitLab is the primary forge since 2026-11-29 and `forge/docs/cost.toml` lists it as a service, but `standards/radar/radar.json` has no GitLab vendor blip, so `cost check` warns COST-003 on forge and nothing holds GitLab to a budget. Add a GitLab vendor blip (ring, `budget` set by Jim, `billing` with a settings check for Jim since agents hold no billing credential, so RAD-007 passes), add a `gitlab_ci_minutes_per_month` limit to `standards/radar/limits.toml` (free 400, scope account, source the GitLab pricing page) and regenerate free-tiers.md. Adding the blip moves a vendor into a ring, so the PR is `needs-human`. Found by the cost actor's cost-drift audit of forge ([report](../../forge/docs/audits/2026-11-29-cost-cost-drift.md)).
