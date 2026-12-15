---
kind: todo
priority: priority
tags: [agent-generated]
epic: Auth0 in production
order: 20
added: 2026-12-12
---

Jim, 2026-12-12: "I said to stay on auth0, but we should set up some monitoring or alerting to let us know if we ever hit the limit." Auth0 built-in email is capped at 10 emails a minute and is for testing only ([readiness](auth0-production-readiness.md) item 1). Since 2026-12-15 sign-in email is moving to Cloudflare Email Service (3,000 a month on Workers Paid, then billed), so watch for failed sends (`fn`) the same way, and for the monthly count nearing 3,000. Alert Jim when a verification or password-reset email fails or is rate-limited, so we know when to move to our own provider. Options to weigh, cheapest first: (a) the [operate watchdog](../../operate/docs/issues/operate-phase-1-watchdog-worker.md) polls the Auth0 logs API each run for failed-notification events (log type `fn`, plus any rate-limit event type Auth0 documents for email), with a minted read-only token holding `read:logs`; (b) an `auth0_log_stream` webhook to the watchdog `/notify` route ([phase 3 signals](../../operate/docs/issues/operate-phase-3-signals.md)), whose shared secret is minted and kept out of OpenTofu state (IAC-002). Also raise a low-urgency alert at, say, 5 emails in a minute or 50 in a day, before the cap bites. Declare the token scope in `docs/secrets.toml` (a permission change: Jim approves in pane), page through the existing operate alert path, and add the check to `standards/settings.toml` if any part stays by hand. Credential changes need Jim.
