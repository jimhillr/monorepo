---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

Session replay records a signed-in reader's name or email. Since sign-in on the public site works again (`redirect_url_for_origin` in `web/src/main.rs`), the header's `AccountButton` (`design_system/dioxus/src/account.rs`) puts the reader's name, username or email in the page as text (`.ds-account-name`, inside a closed `details` that rrweb still snapshots) and in the summary's `aria-label`, and `web/public/posthog.js` masks text only for `[data-ph-mask]`, which nothing in the app sets. So on `cookbook.jimhillr.com` every recording of a signed-in reader without Do Not Track or Global Privacy Control sends their account name, usually their email, to PostHog (US). The home page's privacy note doesn't say so. Fix: give the design system's `.ds-account` root the `ph-no-capture` class (PostHog blocks the whole element in recordings and autocapture) so every product that adopts replay inherits it, add `.ds-account` to `maskTextSelector` in `posthog.js` as a second guard, and pin both with tests beside the existing PostHog tests in `web/src/main.rs` and `account.rs`. Then ask Jim whether to delete the existing recordings of signed-in visits in PostHog (a dashboard step, so a human task with a runbook if he says yes). Moot once [remove-public-sign-in](remove-public-sign-in.md) lands, except for the design system guard. $0. Found by the [risk audit 2026-12-19](../docs/audits/2026-12-19-cookbook-risk.md).
