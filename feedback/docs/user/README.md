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
Support requests come in phase 5.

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
`SupportReply` values, from `staff` or the `user`.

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
