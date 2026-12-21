---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Blue Eel learner rights / Phase 3: guardian-approved grants"
order: 31
added: 2026-12-21
---

Give consent level 2 (sharing a learner, [decision 0006](../docs/decisions/0006-guardian-learner-expert-rights.md) items 3 and 5) its method: a **signed consent form**, the FTC's first listed method of verifiable parental consent. Jim decided both parts on 2026-12-21 in the thread that built the grant pages:

- "Let's verify consent via a consent form. So the app should merely inform the expert or the educator that a guardian is wanting to share, the expert or educator then does a process outside of the app and returns to the app to approve that consent has been given."
- The expert or educator **uploads the signed form** when they confirm, and Blue Eel keeps it (his pick over a tick only: Blue Eel, not the expert, answers to COPPA for the consent).

Build:

- In `authz/consent.toml`, level 2 gets the method `signed-form`, open while the lawyer review (HUM-EQXE) is pending as level 0 is (`open_while_review_pending`), with a comment quoting Jim. The review still checks the form's wording.
- The Worker ([`blue_eel_manage_worker/src/grants.rs`](../blue_eel_manage_worker/src/grants.rs)): a guardian's approval (share, share link, approve, accept follow) makes the grant **waiting for consent**, not live; nothing is shared and `open` refuses it. The grantee sees it in `held` as waiting, with the form to download, and a new action confirms consent with the uploaded form (a PDF or photo, size-capped). Then the learner's consent level becomes 2 with method `signed-form`, the grant goes live, and the history records who confirmed and when. A grant nobody confirms ends after 14 days like a request.
- The form: a plain-words consent form in `docs/privacy/` (learner nickname, what is shared from the learner notice, with whom, for how long, how to stop, the guardian's signature and date), compiled into Blue Eel so the expert downloads the same words the notice holds.
- Keeping it: encrypted in R2 (or D1 if small enough) under the learner, listed on the guardian's Data page and in their export, deleted with the learner and in the delete batch and restore replay, and named in `docs/privacy/learner-notice.toml` (notice version bump). Check post-quantum crypto and the encryption audit's rules for the key.
- Blue Eel: on Learners shared with me, a waiting grant says "A guardian wants to share {nickname}: get their signed consent form, then upload it here", with the form's download and the upload; the guardian's Sharing view shows a share as "waiting for the signed form".
- Update `docs/threat.toml` SPK-T22 (a forged or wrong form, an expert confirming without one) and the user guides, and add the form to the lawyer review's list.

`LEARNER_SHARING` goes on only after this lands, which replaces the per-user flag idea for sharing ([flags-personas-4-blue-eel](flags-personas-4-blue-eel.md) still adds flags for other features). Screenshots in the PR.
