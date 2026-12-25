---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Make `chores creds change ask` judge checks as the merge gate does when a cancelled run is left behind. On 2026-12-24 [PR 2144](https://github.com/jimhillr/monorepo/pull/2144) had passed every check and the gate said so (`checks_ok`), but `ask` exited 1 with "ci / ci (${{ matrix.project }}) ended cancelled", and only a new commit would have cleared it. It happened again on 2026-12-25 with [PR 2231](https://github.com/jimhillr/monorepo/pull/2231), a fix wanted during a game, which cost a second full run of its checks.

**Cause.** The pull request was marked ready seconds after a push to it as a draft. The draft's run then cancelled the real one (`cancel-in-progress` in [pull-request-ci.yml](../../.github/workflows/pull-request-ci.yml)) before its matrix was read, which leaves a check under the unexpanded name that no later run replaces. Moving it back to draft, waiting 20 seconds and marking it ready ran CI properly, but the leftover stays on the commit.

**Fix.** The gate stops counting such a leftover once an expanded job of the same matrix passes later ([checks.rs](../../forge/ci/gate/src/checks.rs)). [ask.rs](../src/ask.rs) says it follows the gate's rule but counts the leftover: give it the same rule, shared rather than copied if the crates allow, and test it with a cancelled placeholder followed by a passing `ci / ci (jimhillr)`, and with one no pass replaced, which must still say no.

**Avoid it at the source.** Open a pull request that is already checked as ready in one step (`chores creds pr --ready`), and don't push to a draft and mark it ready straight after. [forge/AGENTS.md](../../forge/AGENTS.md) and the `open-pull-request` skill say every pull request opens as a draft, which is Jim's rule, so ask him before changing it; otherwise have `creds change update --ready` wait until the draft's run has ended.
