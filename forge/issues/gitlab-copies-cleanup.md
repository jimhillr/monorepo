---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 14
added: 2026-12-23
---

GitLab holds a copy of every `claude/*` branch the relay sends to GitHub. Deleting a branch through the relay deletes both, but the cleanup of closed pull requests' branches (`all-retire-resources.yml` through `all-delete-branches.yml`) deletes only GitHub's, so copies pile up on GitLab, and every push reads GitLab's list of branches first. Delete a copy when its GitHub branch is deleted: the cleanup deletes the branch through the relay, or the merger deletes GitLab's copy when it closes a landed change. Never delete a branch with an open merge request.

Cost now, at 5x and at 100x: none in money; about one GitLab call a landed change.
