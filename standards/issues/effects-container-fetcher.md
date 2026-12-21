---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-21
---

The effect list (`standards/effects/clippy.toml`) names `worker::Fetch::send` and `worker::Request::new_with_init` as outbound network, but not `worker::Fetcher::fetch` or `worker::Fetcher::fetch_request`, which reach a service binding or a Container's port (`Container::get_tcp_port`). Bear Down's `Oddsmaker` asks the odds Container through `Fetcher::fetch` (`bear_down/live/src/glue/oddsmaker.rs`) with no `#[expect]` because clippy finds nothing to flag. Add both methods (`allow-invalid = true`), run `chores effects --sync`, and add the `#[expect(clippy::disallowed_methods)]` with its reason where they are used.
