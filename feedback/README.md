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
| [`model`](model/) (`feedback_model`) | Both | `UserFeedback`, `Vote`, `SupportRequest`, `SupportReply`; the review toolbar's `Comment`, `Reply`, `Resolve` and `Anchor`; the `feedback.jsonl` line format shared with pane's ratings; re-anchoring; email and phone scrubbing | 1 |
| [`help`](help/) (`feedback_help`) | Build and browser | In-app user guides: a project's `docs/user/*.md` compiled into the app as sections with anchors | 3 |
| [`widget`](widget/) (`feedback_widget`) | Browser | The feedback form with no UI framework: what was picked and typed, the exact preview, one send per 30 seconds, the same-origin send | 4 |
| [`dioxus`](dioxus/) (`feedback_dioxus`) | Browser | `HelpPanel` and `HelpLink` (phase 3) and `FeedbackForm` (phase 4) for Dioxus 0.7 apps (every app is on 0.7, so there is no 0.6 feature) | 3, 4 |
| [`worker`](worker/) (`feedback_worker`) | Server | `/api/feedback` for a product's Worker; `/api/support` comes in phase 5 | 4 |
| `widget`, `dioxus`, `worker` | Both | Support requests and their private link | 5 |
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

## In-app user guides

- **One source.** A product's `build.rs` calls
  `feedback_help::build::embed("../docs/user")`; the app gets the guide
  with `feedback_help::include_guide!()` as `GUIDE`. The Markdown parser
  runs only at build time.
- **Plain and safe.** Raw HTML and pictures are dropped (a picture keeps
  its words), so the guide runs and fetches nothing (FDBK-005).
- **Links stay true.** Links between guide pages become `#anchor` links
  with the forge's heading slugs; a link to a missing page or heading
  fails the build (FDBK-009). Web links open in a new tab; links into the
  repository or to a forge keep their words but aren't links, since
  apps never link to GitHub.
- **In the app.** `HelpPanel` shows the guide with Getting help first, a
  search over its headings and a deep link to every section; `HelpLink`
  is the 44 px "?" beside a setting. Only Dioxus 0.7: every app has left
  0.6. Blue Eel is the first app with it (`/help`).

## The form and the route

- **Nothing until Send.** `FeedbackForm` draws, takes choices and shows
  its preview with no request; Send makes one `POST /api/feedback` on
  the page's own origin, with no cookies and nothing cached (FDBK-001,
  FDBK-004). A page sends at most once per 30 seconds.
- **The preview is the body.** The preview is `Form::preview`, the same
  string Send posts, with emails and phone numbers already replaced.
- **The route keeps only that.** `feedback_worker::check` refuses another
  origin (403), anything but a JSON `POST` under 4 KB, fields the model
  doesn't declare and feedback for another product; it answers synthetic
  traffic without keeping it. The product's own rate-limit binding then
  answers 429, and `product_db`'s daily budget 503. The row is the
  person's choices, the build and the time: no address, cookie or id.

## Develop

```bash
mise run ci     # fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
```

Requirements: [docs/requirements.md](docs/requirements.md). User guide:
[docs/user/README.md](docs/user/README.md).
