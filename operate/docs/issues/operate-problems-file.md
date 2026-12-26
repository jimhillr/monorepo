---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Operate 0005 / Phase 1: levels beside the checks"
order: 5
added: 2026-12-26
---

Build `problems.toml`, the file where a service says where to ask what is wrong and how much each problem matters ([operate decision 0005](../decisions/0005-three-alarm-levels.md), items 1 to 5). Start once Jim has accepted the decision.

1. The format and its reader in a small crate in `operate`: `ask`, `no_answer`, optional `open`, and a `key` and `level` (`high`, `low`, `warning`) for each problem. Write it up beside [the subscription format](../subscription-format.md).
2. `chores problems` prints every check with its project and level. With `--check` in the audit it fails on a file that doesn't read, a key listed twice, an address that isn't `https` on our own hosts, and any `high` until [the first high page is ready](operate-before-the-first-high-page.md).
3. A PR that raises or lowers a level is marked as needing Jim, like a changed `must` requirement.
4. Bear Down live's file, every key a `warning`, and a test that `bear_down/live/src/watch.rs` can't report a key the file lacks. That redeploys Bear Down live, so land it with no game on.
5. Move Bear Down live's row out of `standards/repo-health.toml` with [product-checks-live-with-the-product](../../../standards/issues/product-checks-live-with-the-product.md), or leave it to that to-do if it lands first.

Done when `chores problems` lists Bear Down live's checks and the audit refuses a `high`.
