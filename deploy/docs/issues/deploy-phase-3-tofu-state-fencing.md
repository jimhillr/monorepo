# Phase 3: tofu_state accepts writes only from the lease holder

- Epic: deploy
- Phase: 3
- Priority: medium

Send the fencing token as `TF_HTTP_USERNAME`. In `tofu_state/src/backend.rs`, check it with `jimhillr-deploy` over a service binding before `LOCK` and `POST`. When an `infra` lease expires, release its state lock. Extend `tofu_state/tests/e2e.sh`. Conformance cases 8 and 9.
