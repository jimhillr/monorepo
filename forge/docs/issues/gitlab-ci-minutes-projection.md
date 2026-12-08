---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Nothing projects GitLab CI minutes, and the numbers say the free 400 a month lasts about a day. GitHub's warm runners took about 12 job-minutes for a one-project PR (run 46271933493: plan 1.1, pane/web ci 5.3, pane/cloudflare ci 2.7, pane/snapshot 1.0, small jobs about 2). GitLab's checks.yml installs apt, mise and rustup in each job and adds Semgrep SAST, so about 15 or more minutes per pipeline is likely. At the 30 MRs a day budget that is about 450 minutes a day, or about 13,500 a month: about 13,000 past the free tier, or about $130 a month at the $10 per 1,000 Jim paid. Decision 0001's phase 2 gate ("a week of projected CI fits the minutes, or the open source grant is approved") isn't met, and the grant isn't open to us (LICENSE.md grants no licence and the GitLab project isn't public). Measure real minutes per pipeline from the GitLab pipelines API, put `gitlab_ci_minutes_per_month` in forge's [service.usage], add a Now, 5x and 100x table, and put the options to Jim with their money cost (fewer jobs per MR, a self-hosted runner on approved compute, CI on GitHub's free public runners via the mirror, or packs with a monthly cap). Decision 0004's "5x: inside GitLab Free's 400 minutes" also needs correcting. Found by the cost actor's cost-drift audit of forge ([report](../audits/2026-11-29-cost-cost-drift.md)).
