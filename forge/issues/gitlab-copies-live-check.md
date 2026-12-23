---
kind: todo
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 13
added: 2026-12-23
---

The relay copies every push it sends to GitHub on to GitLab ([secrets/service](../../secrets/service/README.md#relay)), tested against real git with stand-in forges. After it deploys, check it live: push a small `claude/*` branch and read `relay: GitLab has the same head` in git's output, see on GitLab that the branch is at the same commit with no pipeline and no merge request, and see the merger's log read the head from GitLab when it lands. Then send GitLab the open changes that were pushed before this: for each approved or ready GitHub branch GitLab lacks, one `git push --no-verify -o ci.skip <relay>/git/copy/<branch>.git +<head>:refs/heads/<branch>`.

Cost now, at 5x and at 100x: none.
