---
kind: todo
priority: priority
tags: [agent-generated]
epic: "CI egress denied by default (forge decision 0020)"
order: 10
added: 2026-12-21
---

Build `forge/egress`, the Rust guard from [forge decision 0020](../docs/decisions/0020-ci-egress-denied-by-default.md) point 5: read [egress.toml](../ci/egress.toml) and the sets a job names, run a loopback DNS resolver that answers only allowlisted names and adds each answer to an nftables set, load rules that drop all other output (loopback, the resolver's upstream and the set allowed), and write allowed and refused hosts (never paths or bodies) to the job summary. Two modes: `audit` logs, `enforce` drops. On GitHub, `enforce` then removes the runner user's `sudo` and `docker` rights. Prebuilt and sha-pinned in [tools.lock](../ci/tools.lock) (decision 0006), no Python, no GitHub-only action. Done when a unit-tested binary refuses a host off the list in a local network namespace and passes one on it.
