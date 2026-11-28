# Phase 1: targets.toml

- Epic: deploy
- Phase: 1
- Priority: medium

Generate `deploy/targets.toml` from every `mise.toml` with `DEPLOY_URL`, plus `infra`, `infra-credentials`, `tofu_state`, `forge/gate` and the self-hosted forge. Each target has a `kind` and `depends_on`. Add a drift check to `//:audit`.
