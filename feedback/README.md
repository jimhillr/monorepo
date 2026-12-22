# feedback

The shared-plane libraries any product embeds so its users can read its
user guide, ask for help and send feedback, on the product's own origin and
sending only what they typed or picked
([plan](../standards/docs/plans/2026-11-user-feedback.md),
[decision 0020](../standards/docs/decisions/0020-user-feedback-and-support.md)).
Plane `shared`, kind `library`. Products are separate companies, so there
is no feedback service: each product runs the routes in its own Worker and
keeps the data in its own D1 database through [product_db](../product_db/README.md).

## Crates

| Crate | Side | What it is | Phase |
| --- | --- | --- | --- |
| [`model`](model/) (`feedback_model`) | Both | `UserFeedback`, `Vote`, `SupportRequest`, `SupportReply`; the review toolbar's `Comment`, `Reply`, `Resolve` and `Anchor`; the `feedback.jsonl` line format shared with pane's ratings; re-anchoring; email and phone scrubbing | 1 (here) |
| `help` | Browser | In-app user guides | 3 |
| `widget`, `dioxus` | Browser | The forms, the exact preview, one send per 30 seconds | 4, 5 |
| `worker` | Server | `/api/feedback` and `/api/support` for a product's Worker | 4, 5 |
| `manage` | Both | The Feedback and Support inbox in a product's app | 5 |

The later phases are issue files with `epic: "User feedback / ..."` in the
root [issues/](../issues/).

## The model

- **Only what the person typed or picked.** Each user type refuses any
  field it doesn't declare, drops the page's query string and fragment,
  and scrubs notes and questions (FDBK-003).
- **The body is the preview.** `body()` is the exact JSON the widget shows
  and sends, and parses back to the same value (FDBK-002).
- **Scrubbing** (`feedback_model::clean`) replaces email addresses with
  `[email]` and phone numbers with `[number]`. The telemetry Worker uses
  the same function.
- **Review lines.** `review::parse_lines` reads a project's
  `evals/feedback.jsonl` (`comment`, `reply`, `resolve`, `rating`,
  `dispute`, one per line) and `review::threads` gathers each comment with
  its replies.
- **Re-anchoring.** `anchor::reanchor` finds a pin's element on a later
  build by selector, then text, then position, or says it moved.

## Develop

```bash
mise run ci     # fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
```

Requirements: [docs/requirements.md](docs/requirements.md). User guide:
[docs/user/README.md](docs/user/README.md).
