---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 1: adults and learners"
order: 10
added: 2026-12-13
---

Finish phase 1 of the [learner rights plan](../docs/plans/2026-12-guardian-learner-expert-rights.md) for [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md). The management Worker's side is built and off (`/api/guardian`, `/api/learner/pair`, migration 0004, `authz/consent.toml`, `docs/privacy/learner-notice.toml`; see the [Worker README](../blue_eel_manage_worker/README.md#guardians-and-their-learners)). Still to build, all behind `GUARDIAN_SIGN_UP`: the management app's Guardian pages (the learner notice rendered from `learner-notice.toml`, the neutral year-of-birth question, add a learner with a nickname and one of the pictures in `src/guardians/check.rs`, a pairing code shown as a QR code of a Blue Eel setup link, unpair, invite and accept a second guardian), with `tests/guardians-wire.json` read by both crates as `learners-wire.json` is; Blue Eel opening that setup link and sending the code with its learner key, then showing the paired learner's picture to tap; Blue Eel's privacy page rendering the notice; a rate limit on wrong pairing and invite codes per key and per account; the expert agreement stating experts are 18 or over (its wording comes from the lawyer review, HUM-EQXE); and e2e cases in `tests/e2e.rs` for the two routes with the switch on.
