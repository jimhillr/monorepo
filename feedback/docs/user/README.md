# feedback: user guide

## Who it's for

Developers of our products who add help, support and feedback to an app or
a Worker. People using a product never see this library by name: they see
the product's Help, Ask for help and Send feedback, which send only to that
product.

## Getting started

Add the model by path to the crate that checks or builds the requests:

```toml
feedback_model = { path = "../../feedback/model" }
```

In a product's Worker, check a request body against the product's own
topics before keeping it:

```rust,ignore
use feedback_model::UserFeedback;

const TOPICS: &[&str] = &["letter", "checking", "settings", "other"];

let feedback = UserFeedback::parse(&body, TOPICS)?; // 400 with the error's text
```

To show the project's user guide in the app, see [Show your user guide in
the app](#show-your-user-guide-in-the-app). To add the feedback form to a Dioxus 0.7 app and keep what it sends in
the product's own Worker, see [Add the feedback form](#add-the-feedback-form).
To add Ask for help, see
[Add Ask for help and the private link](#add-ask-for-help-and-the-private-link).
To answer requests and read feedback in the product's app, see
[Add the staff inbox to the product's app](#add-the-staff-inbox-to-the-products-app).
To let its admin grant an agent an hour of read-only access, see
[Let the admin grant agents access](#let-the-admin-grant-agents-access).

## How to ...

### Add the feedback form

In the app's browser crate:

```toml
feedback_dioxus = { path = "../../feedback/dioxus" }
```

```rust,ignore
use feedback_dioxus::{FeedbackForm, Product, Topic};

let product = Product {
    name: "blue-eel".into(),
    build: env!("CARGO_PKG_VERSION").into(), // or the commit the app was built from
    topics: vec![Topic::new("letter", "A letter"), Topic::new("other", "Something else")],
};
rsx! { FeedbackForm { product, on_close: move |()| open.set(false) } }
```

The form links its own stylesheet, in design_system tokens, so the app's
Content Security Policy can stay at `connect-src 'self'` with no inline
style. The topics must match the Worker's.

Beside something the page showed, such as a game and its verdict, pass
`about`; it is sent and previewed with the rest, as short codes only. With
one topic, the form picks it and doesn't ask "What is it about?":

```rust,ignore
use feedback_dioxus::About;

let about = About {
    item: "2026_12_PHI_DAL".into(),
    shown: "doesnt_matter".into(),
    variant: Some("a".into()), // the A/B arm, if any
};
rsx! { FeedbackForm { product, about } }
```

### Keep feedback in the product's Worker

In the product's Worker crate, with `feedback_worker = { path =
"../../feedback/worker", features = ["worker"] }`:

```rust,ignore
const FEEDBACK: feedback_worker::Config = feedback_worker::Config {
    product: "blue-eel",
    topics: &["letter", "other"],
    limiter: "FEEDBACK_LIMITER",
};

if req.path() == feedback_worker::PATH {
    return feedback_worker::handle_feedback(req, &env, &FEEDBACK).await;
}
```

Bind the product's own database as `DB` and a rate limiter in
`wrangler.toml`, and add the `feedback` table from
`feedback_worker::migration()` to the product's migrations (a copy is in
[worker/migrations](../../worker/migrations/0001_feedback.sql)):

```toml
[[ratelimits]]
name = "FEEDBACK_LIMITER"
namespace_id = "<a number of the product's own>"

  [ratelimits.simple]
  limit = 5
  period = 60
```

The route answers 202 when it kept the feedback (or dropped synthetic
traffic), 400 with the reason, 403 from another site, 429 past the limiter
and 503 when the product's daily write budget is spent. List
`/api/feedback` as a surface in the product's risk model.

### Add Ask for help and the private link

People ask without giving an email or a name and get a private link to read
the answer. In the app's browser crate, with `feedback_dioxus`:

```rust,ignore
use feedback_dioxus::{AskForHelp, Helpdesk, MyRequests, SupportLink, Topic};

let desk = Helpdesk {
    name: "blue-eel".into(),
    build: env!("CARGO_PKG_VERSION").into(),
    subjects: vec![Topic::new("using", "Using Blue Eel"), Topic::new("other", "Something else")],
};
// In Help: the form, then the links this browser keeps.
rsx! { AskForHelp { desk: desk.clone() } MyRequests {} }
// On the route /support/:id (the secret is in the fragment):
rsx! { SupportLink { desk } }
```

`AskForHelp` sends only when the person presses Send, then shows the link
and keeps it in `localStorage`. `SupportLink` reads the request when the
page opens and sends a reply when they press Send. `MyRequests` reads only
`localStorage`. The subjects must match the Worker's.

### Answer support requests in the product's Worker

With `feedback_worker` and its `worker` feature:

```rust,ignore
use feedback_worker::support::{self, SupportConfig};

const SUPPORT: SupportConfig = SupportConfig {
    product: "blue-eel",
    subjects: &["using", "other"],
    limiter: "FEEDBACK_LIMITER",
};

if req.path().starts_with(support::ASK_PATH) {
    return feedback_worker::handle_support(req, &env, &SUPPORT).await;
}
```

Add the tables from `support::migration()` to the product's migrations (a
copy is in [worker/migrations](../../worker/migrations/0002_support.sql)),
and call `feedback_worker::sweep_support(&env)` from the product's daily
scheduled handler: it closes answered requests after 30 days without a
reply and deletes closed ones after 12 months. List `/api/support` as a
surface in the product's risk model.

The routes answer 201 with the link's id and secret, 200 with the request
and replies, 404 for a wrong link, 409 for a reply on a closed request,
429 past the limiter and 503 when the daily write budget is spent. Staff
answer in the product's app: see the next section.

### Add the staff inbox to the product's app

With `feedback_manage`: the `worker` feature in the product's Worker, the
`ui` feature in its app. In the Worker, after `auth_sdk_token_check`
verified the access token, decide whether this person answers support
with the product's own permission check, then hand both paths over:

```rust,ignore
use feedback_manage::wire::{FEEDBACK_PATH, SUPPORT_PATH};

if path == FEEDBACK_PATH || path == SUPPORT_PATH {
    // The product's own check: its admin, or a level it gives support.
    let allowed = access.check(&user.sub, "manage").await;
    return feedback_manage::handle_staff(req, &env, allowed).await;
}
```

In the app, show the pages only to staff, with the same subjects and
topics the product's forms use:

```rust,ignore
use feedback_manage::ui::{FeedbackInbox, SupportInbox, Topic};

rsx! {
    SupportInbox { subjects: subjects.clone(), token: token.clone() }
    FeedbackInbox { topics, token }
}
```

The Support page lists requests waiting for you first; **Open** shows the
question and every reply, **Send answer** puts your answer on the
person's private link, and **Close the request** ends it. Nobody gave
contact details, so never ask for an email or phone number in an answer.
The Feedback page lists what people sent, newest first, by topic. List
`/api/manage` as a surface in the product's risk model.

### Let the admin grant agents access

An agent reads feedback only while a grant from the product's admin lasts
([decision 0001](../decisions/0001-two-kinds-of-feedback-and-the-agent-read-api.md)).
In the product's Worker, mount the agent's routes, which need no sign-in,
and the admin's, which do:

```rust,ignore
use feedback_manage::wire::agent::AGENT_PATH;
use feedback_worker::agent::{ASK_PATH, AgentConfig, POLL_PATH};

const AGENTS: AgentConfig = AgentConfig {
    product: "blue-eel",
    kinds: &["form", "support"],           // what a grant unlocks
    since_days: 90,                         // how far back it reads
    approve_path: "/manage/agent-access",   // the page's route in the app
    limiter: "FEEDBACK_LIMITER",
};

if path == ASK_PATH || path == POLL_PATH {
    return feedback_worker::handle_agent_access(req, &env, &AGENTS).await;
}
if path == AGENT_PATH {
    // The admin only, not everyone who answers support.
    let admin = access.is_admin(&user.sub);
    return feedback_manage::handle_agent_admin(req, &env, admin).await;
}
```

Add the tables from `feedback_worker::agent::migration()` to the product's
migrations (a copy is in
[worker/migrations](../../worker/migrations/0003_agent_access.sql)), and
call `feedback_worker::sweep_agent_access(&env)` from the product's daily
scheduled handler. In the app, route the page at `approve_path` and at
`approve_path/:code`, for the admin only:

```rust,ignore
use feedback_manage::ui::{AgentAccess, Topic};

let kinds = vec![Topic::new("form", "Feedback people sent"), Topic::new("support", "Support requests")];
rsx! { AgentAccess { code, kinds, token } }
```

An agent then asks, sends the admin the link and polls:

1. `POST /api/agent/access` with `{"product","reason"}` (a reason of at
   most 200 characters) answers 201 with `code`, `approve_link`, `secret`,
   `expires_at` and `poll_seconds`.
2. The admin opens the link, checks the code and what it unlocks, and
   presses **Approve** or **Deny** within 10 minutes.
3. `POST /api/agent/access/poll` with `{"code","secret"}`, every
   `poll_seconds`, answers `{"state"}`: `pending`, `denied`, `expired`, or
   `granted` with the `token` and its `expires_at`. The token is handed
   out once and works for 1 hour from Approve.

The same page lists every live grant with **Revoke**, which ends it at
once. List `/api/agent/access` as a surface in the product's risk model.

### Show exactly what will be sent

Build the value from what the person picked and typed, then show
`feedback.body()` in the preview and send that same string. A body that
parses is the one that was shown (FDBK-002).

### Take a vote

`Vote::parse(&body, &["yes", "no", "confusing"])` checks a one-tap vote on
an item (such as a game id) with an optional short note.

### Accept a support question

`SupportRequest::parse(&body, SUBJECTS)` checks the subject and scrubs the
question (at most 2,000 characters, 8 KB body). Replies are
`SupportReply` values, from `staff` or the `user`, and the private link
shows a `SupportThread`.

### Scrub text

`feedback_model::clean(text, max)` replaces email addresses with `[email]`
and phone numbers (7 or more digits) with `[number]`, drops control
characters and cuts the text to `max` characters.

### Read review comments

`review::parse_lines(&text)` reads a project's `evals/feedback.jsonl`; an
error names the line. `review::threads(&lines)` gives each comment with its
replies and whether it is resolved. To place a pin on today's page, read the
page into `anchor::Element`s and call `anchor::reanchor`.

### Show your user guide in the app

Add the build side and the components:

```toml
[dependencies]
feedback_help = { path = "../../feedback/help" }
feedback_dioxus = { path = "../../feedback/dioxus" }

[build-dependencies]
feedback_help = { path = "../../feedback/help", features = ["build"] }
```

Compile the guide in `build.rs`, then show it on a page of its own:

```rust,ignore
// build.rs
feedback_help::build::embed("../docs/user");

// src/pages/help.rs, routed at `/help#:section`
feedback_help::include_guide!();

#[component]
pub fn Help(section: String) -> Element {
    rsx! { feedback_dioxus::HelpPanel { guide: GUIDE, open_at: section } }
}
```

Every page of `docs/user` shows, `README.md` first, with its
`## Getting help` at the top. Each heading's anchor is the page's name
and the heading's slug, such as `#blue-eel-getting-help` (the README's
headings have no page name). A link to a guide page or heading that
doesn't exist fails the build, so fix the guide when it does. Put
`HelpLink { to: "/help#<anchor>", label: "<what it helps with>" }` beside a
setting to open its section. Pictures show as their words for now.

## Getting help

Open an issue file in the root [issues/](../../../issues/) with
`epic: "User feedback"`. The design is in the
[user feedback plan](../../../standards/docs/plans/2026-11-user-feedback.md).
