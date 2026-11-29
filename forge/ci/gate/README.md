# forge/ci/gate

The `jimhillr-gate` rules (forge decision 0004), in Rust: a library (`default-features = false` builds for wasm, so the merger Worker can run the same rules with no CI minutes) and a `jimhillr-gate` binary (feature `cli`) that reads a host's API. Whatever runs it takes the crate and `standards/reviewers.toml` from main, never from the change being checked.

- `jimhillr-gate [reviewers.toml]`: the GitLab job. A merge request passes when every (domain, project) cell it touches has an approval, after its head commit, from someone holding that domain's role over the project (or a human holding it opened it). A rebase that keeps GitLab's patch id keeps the approval. Machine accounts never count. Any API error, or a diff too big to list, fails closed.
- `jimhillr-gate --github OWNER/REPO SHA [reviewers.toml]`: the same rule on a GitHub pull request's reviews, read only: each reviewer's latest decision counts, only on the exact head commit, and every `NAME[bot]` login is a machine. On GitHub the required `jimhillr/gate` status comes from the gate Worker (`forge/gate`) as the `jimhillr-gate` App.

It replaces `../gate.py` (no Python, Jim 2026-11-29), which the frozen bootstrap still runs until the merger Worker takes the gate over; its output format, which the merger reads, is the same word for word. The rules are pure modules (`policy`, `gitlab`, `github`) tested without a network.
