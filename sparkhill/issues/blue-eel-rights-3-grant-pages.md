---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 31
added: 2026-12-21
---

The Blue Eel half of rights phase 3 ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 5). The API Worker's half is built: `/api/grants` ([`blue_eel_manage_worker/src/grants.rs`](../blue_eel_manage_worker/src/grants.rs), wire in `src/grants/wire.rs` and `tests/grants-wire.json`), grants on the Data page, in the delete batch and the restore replay, and `follow_learner` and `share_learner` invitations on `/api/join` with their words in `docs/privacy/learner-notice.toml`. Build, in Blue Eel's guardian mode ([decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) item 13, `blue_eel/src/guardian_mode.rs`), not the management app:

- Blue Eel's own copy of the grants wire, held equal to `tests/grants-wire.json` by a test, as `guardian_mode/wire.rs` is.
- The guardian's sharing: share by an expert's email, make a share link, and for each grant renew and stop; the plain list of what a grant shares from the notice before every approval.
- **My learners** shows requests waiting for the guardian first ([decision 0008](../docs/decisions/0008-journeys-by-actor.md) item 9), with approve and decline; `/api/me`'s `waiting` gains their count.
- `/join` accepts the two new kinds after sign-in: a guardian picks the learner and approves a follow link (`accept_follow`), an expert or educator accepts a share link (`accept_share`). Today the page only accepts a second guardian's code.
- The expert's empty **Learners shared with me** ([decision 0008](../docs/decisions/0008-journeys-by-actor.md) item 7) gives the expert their follow link (`follow_link`) in place of the words about typing the expert's email, and lists `held` grants; opening one calls `open`, which writes the history row.
- The Share panel during a learner session calls `ask` with the guardian's session token and the learner's ID (see [retire device sharing](blue-eel-rights-3-retire-device-sharing.md)).

Before `LEARNER_SHARING` can go on, even per user: a guardian has no way yet to reach consent level 2, because `authz/consent.toml` names no method for it until the lawyer review (HUM-EQXE) does, and every approval checks it. Jim (2026-12-20) wants sharing behind per-user flags experts can turn on rather than a hard block on the lawyer, so ask Jim how an expert's flag and the consent check meet before building the switch ([flags-personas-4-blue-eel](flags-personas-4-blue-eel.md)). Update `docs/threat.toml` SPK-T22, the user guide and Blue Eel's privacy page as the pages land. Screenshots in the PR.
