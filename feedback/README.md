# feedback

The shared-plane libraries any product embeds so its users can read its
user guide, ask for help and send feedback, on the product's own origin and
sending only what they typed or picked
([plan](../standards/docs/plans/2026-11-user-feedback.md),
[decision 0020](../standards/docs/decisions/0020-user-feedback-and-support.md)). Signed-in senders are tagged by role, and agents read feedback only
through each product's admin-granted agent read API
([feedback decision 0001](docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)).
Plane `shared`, kind `library`. Products are separate companies, so there
is no feedback service: each product runs the routes in its own Worker and
keeps the data in its own D1 database through [product_db](../product_db/README.md).

## Crates

| Crate | Side | What it is | Phase |
| --- | --- | --- | --- |
| [`model`](model/) (`feedback_model`) | Both | `UserFeedback`, `Vote`, `SupportRequest`, `SupportReply`, `SupportThread` and the private link (`Created`, `LinkBody`); the review toolbar's `Comment`, `Reply`, `Resolve` and `Anchor`; the `feedback.jsonl` line format shared with pane's ratings; re-anchoring; email and phone scrubbing; what an agent may see (`agent_view`) | 1, 5, decision 0001 |
| [`help`](help/) (`feedback_help`) | Build and browser | In-app user guides: a project's `docs/user/*.md` compiled into the app as sections with anchors | 3 |
| [`widget`](widget/) (`feedback_widget`) | Browser | The feedback form with no UI framework: what was picked and typed, the exact preview, one send per 30 seconds, the same-origin send; the Ask for help form, the private link's reads and replies, and the links this browser keeps (`localStorage`). An app that isn't in a browser, such as Blue Eel's native app, gives its own way to send and keep, once (`app::run_in`) | 4, 5 |
| [`dioxus`](dioxus/) (`feedback_dioxus`) | Browser | `HelpPanel` and `HelpLink` (phase 3), `FeedbackForm` (phase 4), `AskForHelp`, `SupportLink` (the page at `/support/<id>#<secret>`) and `MyRequests` (phase 5) for Dioxus 0.7 apps (every app is on 0.7, so there is no 0.6 feature) | 3, 4, 5 |
| [`worker`](worker/) (`feedback_worker`) | Server | `/api/feedback` and `/api/support` (ask, read, reply) for a product's Worker; the support tables, the staff answer and close writes, and the retention sweeps (`sweep_support`, `sweep_feedback`); `/api/agent/access` (an agent asks and polls) and its sweep (`sweep_agent_access`); `/api/agent/feedback` (the agent-safe read, `handle_agent_feedback`) | 4, 5, decision 0001 |
| [`manage`](manage/) (`feedback_manage`) | Both | The Feedback and Support inbox pages of a product's app (`ui`: `FeedbackInbox`, `SupportInbox`) and the staff routes behind its own sign-in (`worker`: `handle_staff` on `/api/manage/feedback` and `/api/manage/support`); the admin's Agent access page (`AgentAccess`, `handle_agent_admin` on `/api/manage/agent-access`) | 5, decision 0001 |

The later phases are issue files with `epic: "User feedback / ..."` in the
root [issues/](../issues/).

## The model

- **Only what the person typed or picked.** Each user type refuses any
  field it doesn't declare, drops the page's query string and fragment,
  and scrubs notes and questions (FDBK-003). Feedback may say what the
  page showed beside the form (`About`: an item, what was shown and an
  A/B variant), as short codes the page sets, never free text.
- **The body is the preview.** `body()` is the exact JSON the widget shows
  and sends, and parses back to the same value (FDBK-002).
- **Scrubbing** (`feedback_model::clean`) replaces email addresses with
  `[email]` and phone numbers with `[number]`, also when they touch
  punctuation or a word (`tel:312-555-1234,`). Scores, records and full
  dates (`2026-12-24`) stay. The telemetry Worker uses the same function.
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
  traffic without keeping it. The product's own rate-limit binding, which
  counts by `pay_gate`'s client, then answers 429, and `product_db`'s
  daily budget 503. The row is the person's choices, what the page showed (`about_item`, `about_shown`,
  `variant`), the build and the time: no address, cookie or id.

Feedback is kept 2 years, then deleted by `sweep_feedback` in the
product's scheduled handler
([PRIV-307](../standards/docs/privacy-promises.md),
[`retention`](worker/src/retention.rs)); what was sent while a product's
page promised a shorter time goes when that time ends.

## Support requests

A person asks without giving contact details and reads the answer on a
private link (FDBK-010, option A in the plan):

- `POST /api/support` keeps the request and answers `201 {"id","secret"}`:
  16 random bytes each. Only the secret's SHA-256 is kept.
- The app keeps `/support/<id>#<secret>` in `localStorage` and shows it.
  The secret stays in the fragment, so it never reaches a server log; the
  page sends it in the body of `POST /api/support/read` and
  `POST /api/support/reply`. A wrong secret and a missing request both
  answer 404.
- Replies are read only when the person opens the link or Help; nothing
  polls.
- States: `open` (waiting for us), `answered` (waiting for them),
  `closed`. An answered request closes after 30 days without a reply, and a
  closed one is deleted with its replies 12 months later, by
  `sweep_support` in the product's scheduled handler.
- Staff answer and close requests in the product's app: see
  [The staff inbox](#the-staff-inbox).

## The staff inbox

`feedback_manage` is the Feedback and Support pages of a product's app
(decision 0018's management app component, now inside the one app per
product) and the routes they call:

- **Behind the product's own sign-in.** The product's Worker verifies the
  access token and checks its own permission (its admin, or a level it
  gives support; `auth_sdk` decisions 0002 and 0006), then calls
  `handle_staff(req, &env, allowed)`. Anyone else gets a 403 before the
  body is read. The pages send the token as a bearer header, with no
  cookies and nothing cached.
- **Lists.** `GET /api/manage/feedback[?topic=]` (newest first) and
  `GET /api/manage/support[?state=open|answered|closed]` (most recently
  changed first), 100 at a time. The lists never read a request's secret
  hash.
- **One request.** `GET /api/manage/support?id=<id>` answers the request
  and every reply, as the private link shows them.
- **Answer and close.** `POST /api/manage/support` with
  `{"action":"answer","id","text"}` (`support::staff_reply`: the request
  waits for the person) or `{"action":"close","id"}` (`support::close`).
  A closed request takes no answer (409); closing it again changes
  nothing. The answer shows on the person's private link the next time
  they open it (FDBK-010).
- **Only known keys.** A query or action with any other key, or a value
  of the wrong shape, is refused, not ignored.

## Agent access

An agent reads a product's feedback only after the product's admin grants
it ([decision 0001](docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)
item 4), and only through [the read route](#the-agent-read-api).

```mermaid
sequenceDiagram
  accTitle: An admin grants an agent one hour of read-only access
  accDescr: The agent asks the product's Worker and gets a code, an approve link and a poll secret. The admin opens the link in the product's app and approves. The agent's next poll returns a token once, which works for one hour or until the admin revokes it.
  participant Agent
  participant Worker as Product Worker
  participant Admin
  Agent->>Worker: POST /api/agent/access (product, reason)
  Worker-->>Agent: code, approve link, poll secret
  Agent->>Admin: the approve link
  Admin->>Worker: signed in: Approve or Deny
  Agent->>Worker: POST /api/agent/access/poll (code, secret)
  Worker-->>Agent: pending, denied, expired or the token, once
```

- **The hour starts at Approve**, not when the agent collects the token.
- **What the page shows is what is granted.** The kinds and the start date
  are kept with the request and copied to the grant, so a deploy in
  between can't widen it.
- **Only hashes are kept** of the poll secret and the token. Requests are
  deleted a day after they were made and grants a day after they ended.
- **The first decision stands.** Two tabs can't both decide, and two polls
  can't both get a token.

## The agent read API

`GET /api/agent/feedback` is the only way an agent reads a product's
feedback ([decision 0001](docs/decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)
items 3 and 5, FDBK-012). It is the privacy boundary: anything it answers
is safe for an agent to see. It never writes.

- **Only a live token reads.** No token, an ended hour and a revoked grant
  all answer the same 401.
- **The grant is the limit.** Items of a kind the admin didn't approve, or
  from before the start they saw, are dropped last, whatever was gathered.
  The filters only narrow it.
- **An allow-list per kind.** Each kind has its own struct with an
  `AgentView` (`feedback_model::agent_view`) that lists every field.
  `AgentItem::new` is the only way into an answer: a field that isn't
  listed, or is named like a name, an email, an account, an address, a
  learner or a tracing, refuses the whole answer (500) rather than leaking.
- **Every text is scrubbed again** on the way out, except short codes the
  view declares, and an id in a page's path becomes `[id]`.
- **Senders are labels** (`expert-1`), made only by `Labels`. The column of
  someone who chose to include their account isn't read at all.
- **What scrubbing can't do.** It finds emails and phone numbers, not a
  name typed into a note. That is why reads are granted, short-lived and
  paraphrased.

`chores feedback read --product <name>` runs the whole flow for an agent
([how](docs/user/README.md#read-feedback-as-an-agent)).

## Develop

```bash
mise run ci     # fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
```

Requirements: [docs/requirements.md](docs/requirements.md). User guide:
[docs/user/README.md](docs/user/README.md).
