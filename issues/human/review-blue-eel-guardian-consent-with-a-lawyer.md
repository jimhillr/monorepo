---
id: HUM-EQXE
project: sparkhill
added: 2026-12-13
unblocks: "sparkhill decision 0006: confirms consent levels 1 and 2, learner sync and grants (pending, not blocking since Jim 2026-12-14: guardian sign-up is live at level 0 in the US)"
runbook: standards/docs/runbooks/review-blue-eel-guardian-consent-with-a-lawyer.md
---

## Requirement

Engage a lawyer who knows children's privacy law (or decide to review it yourself) and have them review sparkhill decision 0006 and its plan: the three consent levels and which verifiable parental consent method each needs (COPPA as amended in 2025, including whether email plus is enough for family-only sync and what sharing with an expert or educator needs), adult confirmation (since 2026-12-30 the year of birth is asked before sign-up, someone under 18 is turned away, nothing is sent or kept about them, and their browser isn't asked again for a day), the learner notice wording, the signed consent form for sharing (sparkhill/docs/privacy/consent-form.txt: its wording, that the expert or educator collects it and uploads it, and how long Blue Eel keeps it; level 2's method since Jim chose it on 2026-12-21, open while this review is pending), retention periods (since 2026-12-30 an account nobody opens for three years is deleted, at least 92 days after an email, and kept if it can't be emailed), the expert agreement, school authorization terms (FERPA and state student privacy laws), and which countries sign-up opens in (GDPR-K consent ages, the UK Children's Code, a DPIA and any EU representative). Record the answers so an agent can write sparkhill/authz/consent.toml and the notice. Covers and replaces the narrower consent review of decision 0005 (once HUM-8CPH, dropped before it landed). Pending, not blocking (Jim, 2026-12-14: "We can deploy without lawyer review. Just ensure we keep lawyer review in the human issues."): guardian sign-up is live at level 0 in the United States already, and the review confirms or changes it and sets the methods for learner sync and every grant in Blue Eel.

## Why it can't be automated

Whether a consent flow meets children's privacy law is a legal judgment Jim owns or a lawyer he engages, and engaging and paying a lawyer is Jim's call; agents never approve putting users at hazard (AGENTS.md: user trust, privacy and safety first).

## Runbook

[Review Blue Eel's guardian consent and learner data rights with a lawyer](../../standards/docs/runbooks/review-blue-eel-guardian-consent-with-a-lawyer.md)
