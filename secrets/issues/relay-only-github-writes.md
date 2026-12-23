---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

The GitHub half is done: `POST /mint {"host":"github.com"}` now hands sessions a read-only token (`session_token_request` in `secrets/service/src/github.rs`), the relay keeps the write token (`relay_token_request`), and `--direct` is gone from `chores creds push|delete|pr`. What's left: keep GitLab's service-account token inside secret management too (stop `/mint {"host":"gitlab.com"}` handing sessions a write token), move the GitHub writes in `chores forge mr create|update|comment` onto the relay (`chores creds pr` and `chores creds change` already cover them; in a session they now get 403), and drop the github/gitlab credential helpers from `chores creds setup` once fetches only use the relay. A minting change: Jim approves it a second time (standards decision 0010).
