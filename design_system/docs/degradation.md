# Graceful degradation and the runway bar

How every app shows its health and slows down, instead of falling over,
when money or capacity runs short
([design_system 0004](decisions/0004-runway-bar-and-graceful-degradation.md),
[plan](plans/2026-12-runway-bar-and-degradation.md)). These rules hold
for every app with a user interface or an API. A check enforces each one
once its phase lands; until then, reviewers do.

## Levels and modes

| Level | Colour token | Mode (from capacity) | Shown when |
| --- | --- | --- | --- |
| `good` | `--ds-health-good` | normal | Money for `low_months` or more, and every capacity meter under 70% projected |
| `watch` | `--ds-health-watch` | conserve | Money for 1 to `low_months`, or a meter at 70% projected |
| `critical` | `--ds-health-critical` | shed | Money for under a month, a meter at 90% projected, or a cap hit |
| `unknown` | `--ds-health-unknown` | normal | The product's API can't be reached, or has no report under 3 days old |

The bar's level is the worse of the suite's money (money in hand only, Jim 2026-12-13) and the product's capacity. The mode follows the capacity level alone, or a manual level from Jim, so a bar that is red only for money slows nothing.
"Paused" is not a level we choose: it is what happens when a vendor cap
stops our code, and the app shell says so.

## Rules

| ID | Rule |
| --- | --- |
| DEG-101 | **The same for everyone.** A throttle is never keyed on whether someone sponsors, on an IP address, or on anything that identifies a person who isn't signed in. Limits are per route, per signed-in account, or per site pass. A paid x402 call is never throttled for runway. |
| DEG-102 | **Essentials are never shed.** Sign-in, deleting an account or its data, exporting data, privacy and safety features, the money page, and saving the person's own work run in every mode. |
| DEG-103 | **Every feature is classified.** Each app lists its features in `docs/degradation.toml` as `essential`, `standard` or `optional`, with what each does in conserve and shed mode. A new feature adds its entry in the same PR. |
| DEG-104 | **Tell the person.** A slowed or refused person sees, in plain words from us, what happened, that it isn't their fault, when to try again, and links to the app's own `/money` page and the sponsor portal (once it takes money). No guilt, no countdowns, no vendor error page where we can avoid one. |
| DEG-105 | **One response shape.** Shed is `503`, a rate limit is `429`, both with `Retry-After`; `402` only for payment. All carry the shared body from `pay402` and the `x-jimhillr-health` header. |
| DEG-106 | **Track no one.** The bar and every notice load nothing from a third party, store nothing, and ask only the product's own API (`GET /v1/health`), once, whose answer is the same for everyone it answers. The sign-in or site pass that API needs is sent; no cookie is, and nothing about the caller is kept. |
| DEG-107 | **Degrade before the cap.** Conserve mode starts at 70% projected so that no product meets a vendor cap first. A product at `critical` for 7 days asks Jim a cost question. |
| DEG-108 | **Never lose work.** Read paths degrade first. A write of someone's own content is queued or refused with a message, never dropped silently. |
| DEG-109 | **Only Jim sets a level by hand**, with a reason and an end date, in `standards/money/health.toml`. |
| DEG-110 | **Customer words only.** The explainer says the app is free and stays free and that sponsorships support the whole suite of apps; it never promises money goes to one app, never links to GitHub or internal docs, and is prerendered on the app's own origin. |
| DEG-111 | **The bar waits for its flags.** It shows to everyone only when `BAR_ON` (every app together, off until sponsorship is live) and the app's own flag are both on, and earlier only to people the app's admin chose, as a preview. An app may leave its flag off for good. |

## The runway bar

- A strip across the very top of the app header: 4 pixels, or 6 pixels
  with a short text label in accessible mode: "Running well", "Running
  low", "May stop soon", "Paused until 00:00 UTC", "Health not known", or
  "Paid for by its maker" when it is red for money alone, since the app
  isn't about to stop.
- A press lands anywhere in the top 12 pixels, so a header keeps its own
  controls at least 8 pixels below the strip. Accessible mode has a
  full-size target.
- One button whose accessible name says the level in words. Pressing it
  opens the explainer, which closes with Escape, a second press or
  **Close**. It opens on its own only when the host's daily limit is hit.
- Colours come from the theme's `health` tokens and meet 3:1 against the
  header background in every theme and mode (the contrast check covers
  them). It never animates (`prefers-reduced-motion` or not).
- `unknown` shows a neutral strip; the explainer then says only that the
  app is free and where the money page is.

## The response body

Shared with the 402 body in `pay402` (cost 0001); fields after `docs` are
optional.

```json
{
  "error": "busy",
  "reason": "capacity",
  "human": "https://sponsor.jimhillr.com/bear-down?from=busy",
  "docs": "https://bear-down.jimhillr.com/api",
  "level": "critical",
  "message": "Bear Down is busy and saving its free hosting. Try again in about a minute.",
  "retry_after_s": 60,
  "money": "https://bear-down.jimhillr.com/money"
}
```

| `error` | Status | `reason` |
| --- | --- | --- |
| `busy` | 503 | `capacity` or `runway` |
| `rate_limited` | 429 | `capacity` or `runway` |
| `site_only` | 403 | `site_only` (product API access design) |
| `payment_required` | 402 | The 402 reasons in cost 0001 |
