# Review how we handle privacy requests with a lawyer

- **Kind:** one-time, then on demand (when the law page's Watch list
  changes or a product opens in a new country)
- **Status:** open ([issues/human/review-privacy-request-handling-with-a-lawyer.md](../../../issues/human/review-privacy-request-handling-with-a-lawyer.md)).
  Pending, not blocking.
- **Time:** about 2 hours of Jim's time: a briefing call, reading the
  answers, a sign-off
- **Cost:** not $0. No free tier applies, so it needs Jim's own decision
  before any engagement ([cost/AGENTS.md](../../../cost/AGENTS.md)); it is
  booked in the financial ledger as paid by Jim only once actually spent.
  It can share one engagement with
  [Blue Eel's consent review](review-blue-eel-guardian-consent-with-a-lawyer.md).

## What it's for

[Risk decision 0005](../../../risk/docs/decisions/0005-privacy-requests-are-self-service.md)
answers privacy mail automatically and closes a request after two
automatic mails and 28 days of silence. Its
[law page](../../../design_system/docs/privacy/requests-law.md) was
written by engineers without opening an official text. Without this
review the design runs on that reading, with its open questions marked.

## Why a person

A legal judgment and a paid engagement are both Jim's alone.

## Before you start

- Read the decision's "Questions for Jim" and the law page's "Questions
  for a lawyer".
- Decide whether to combine it with Blue Eel's consent review.

## Steps

1. Send the lawyer the decision, the law page, the automatic answer's
   text (`design_system/privacy_inbox/src/reply.rs`) and
   [the privacy policy](../../../design_system/docs/privacy/policy.md).
2. Ask for a written answer to each of the seven questions, and for any
   row of the law page they find wrong.
3. Tell any thread the answers. An agent then corrects the law page and
   its marks, amends the decision, and opens to-dos for what changes.

## Where secrets go

None. The task makes no secret.

## Verify

The law page's seven questions each have an answer and a date, and its
review date in `standards/repo-health.toml` is set. Then tell any thread
"done" so it deletes the issue.

## Undo or rotate

None. A later review replaces this one's answers.
