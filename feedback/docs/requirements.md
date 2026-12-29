# feedback requirements

What the feedback libraries promise the people who use our products and
the products that embed them. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-22 from the
[user feedback plan](../../standards/docs/plans/2026-11-user-feedback.md#requirements),
which Jim approved on 2026-11-28 (PR 915). They wait for his approval here.
Phase 1 builds only the model, so most are checked by later phases.

## FDBK-001: Nothing is sent until the user presses Send

- Priority: must
- Why: Our apps promise that nothing leaves the device on its own.
- Accept: opening help or a form, typing and cancelling make no request;
  Send makes exactly one; reading a support answer happens only when the
  user opens Help.

## FDBK-002: The user sees exactly what is sent

- Priority: must
- Why: Consent means knowing what you agree to.
- Accept: the preview shows every field; the request body equals the
  preview.

## FDBK-003: Only what the user typed or picked is sent

- Priority: must
- Why: No tracking (SPRK-006).
- Accept: feedback holds only product, build, page (no query string),
  topic, rating and note, and what the page showed beside the form
  (an item, what was shown and an A/B variant, as short codes the page
  sets); support adds only subject and question; no id,
  cookie, storage value, screenshot, DOM or error text; no IP address is
  stored; emails and phone numbers are replaced.

## FDBK-004: It works under a same-origin-only CSP

- Priority: must
- Why: Blue Eel's headers allow `connect-src 'self'` only.
- Accept: every request goes to the page's own origin; no inline script,
  eval or style beyond what the host already allows.

## FDBK-005: Help works offline

- Priority: should
- Why: A grown-up helping a learner may have no signal.
- Accept: the help panel shows the product's user guide with the network
  off.

## FDBK-006: Feedback becomes work

- Priority: should
- Why: Feedback nobody reads is worse than none.
- Accept: each week's aggregates are in the product's own database, never
  in a Git branch, and on pane's Feedback page within 8 days, and each
  actionable item has an issue file within 8 more.

## FDBK-007: Any of our web apps can embed it in a few lines

- Priority: should
- Why: Every product needs it, so adding it must be cheap.
- Accept: a Dioxus 0.6 and a Dioxus 0.7 app each add help, support and
  feedback with one dependency and under 20 lines of UI code, plus
  mounting `feedback/worker`; both are covered by Playwright tests.

## FDBK-008: Everyone can use it

- Priority: should
- Why: Help and feedback must reach every user, whatever their abilities.
- Accept: every control has a label, works by keyboard, meets WCAG 2.2 AA
  in every design_system theme and mode, and fits a 360 px wide screen.

## FDBK-009: An app shows its own user guide

- Priority: should
- Why: Jim (2026-11-28): surface the user guides inside the apps.
- Accept: every page of `docs/user/` shows in the app, identical to the
  committed Markdown, with working links and section deep links; a broken
  internal link fails the build.

## FDBK-010: A user can get an answer without giving contact details

- Priority: should
- Why: Jim wants support, and SPRK-006 rules out collecting contact
  details.
- Accept: a support request returns a private link that shows the request
  and every reply; replies written in the management app appear there;
  without the link no one can read the request.

## FDBK-011: One product can never read or fill another's data

- Priority: must
- Why: Products are designed as separate companies (Jim, 2026-11-28).
- Accept: each product binds only its own D1 database, its queries go
  through `product_db` (no raw SQL, a test checks each query shape), and a
  product past its write budget is refused without affecting others.

## FDBK-012: An agent sees only agent-safe fields

- Priority: must
- Why: Jim (2026-12-23): "Anything the API exposes to an agent should be
  safe for an agent to see."
- Accept: an agent reads feedback only through the product's agent read
  API, with a token the product's admin approved within the last hour and
  didn't revoke; it sees only the kinds and the time the admin approved;
  no answer has a name, email, account id, IP address or anything about a
  learner as a field; emails and phone numbers in a text are replaced;
  senders are labels such as `expert-1`, never who they are, even when
  they chose to include their account; the API never writes.
