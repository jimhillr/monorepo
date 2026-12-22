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

The routes, storage and forms come in later phases; until then the model is
what products share.

## How to ...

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

## Getting help

Open an issue file in the root [issues/](../../../issues/) with
`epic: "User feedback"`. The design is in the
[user feedback plan](../../../standards/docs/plans/2026-11-user-feedback.md).
