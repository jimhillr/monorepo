---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 6: public dependencies cleared"
order: 61
added: 2026-12-29
---

Stop depending on GitHub's artifact attestations, which GitHub Free gives to public repositories only ([docs](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations), [private GitHub plan](../docs/plans/2026-12-private-github.md#status-2026-12-29)). `tools-chores.yml`, `tools-clis.yml` and `tools-ci-image.yml` attest what they build, and `pull-request-ci.yml` and `all-free-tier-usage.yml` run a prebuilt CLI only after `gh attestation verify` ([decision 0006](../docs/decisions/0006-prebuilt-ci-tools.md) amendment). On a private repository the check fails, so each push builds the CLIs again.

Replace it with a check we own, that no pull request can satisfy for its own bytes: the digests in `forge/ci/tools.lock` as `main` has them, or a signature by a key only a job on `main` can use. Compare both in an amendment to decision 0006, and say what a leaked key or a changed lock file could reach. A new key needs Jim's approval. $0 a month. Done when the PR checks run the prebuilt CLIs with no call to `gh attestation`, and a test shows a binary with the wrong digest or signature is refused.
