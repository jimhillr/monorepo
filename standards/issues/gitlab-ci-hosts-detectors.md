---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`cost check` warns COST-009 on forge for three hosts no detector knows: mise.run and sh.rustup.rs (installers, free, so [[allow]] entries with a why in standards/radar/detectors.toml) and gitlab.com (forge/merger/src/decide.rs and the merger's wrangler.toml), which is the GitLab vendor. Add a detector that maps a gitlab.com API host, a `.gitlab-ci.yml` or a forge/ci/gitlab file to the GitLab blip once it exists (issue gitlab-radar-vendor-blip.md), so a project that starts using GitLab without listing it raises COST-007. Found by the cost actor's cost-drift audit of forge ([report](../../forge/docs/audits/2026-11-29-cost-cost-drift.md)).
