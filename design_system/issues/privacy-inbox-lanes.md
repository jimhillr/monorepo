---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 10
added: 2026-12-24
---

Show Jim only the privacy mail automation can't finish ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md), section 3; Jim, 2026-12-24: "It should only hit pane once the automation has reached it's limit"). In [`privacy_inbox`](../privacy_inbox/README.md): give every request a lane (`answered`, `needs_person`, `urgent`, `not_person`) set by code, never a model. A reply to our answer (`In-Reply-To` or `References` names `answer-<id>@jimhillr.com`) or a further message from a sender with an open request moves it to `needs_person`. A message that got no answer because SPF or DMARC failed, the cap was reached or the send failed is `needs_person`, marked "couldn't answer". A match on a new `words.toml` (court, subpoena, warrant, attorney, solicitor, regulator, authority, complaint, police and the like) or a government or regulator sender domain is `urgent`. Bounces, bulk, automatic mail, reports and program addresses are `not_person`, erased after 30 days. `open_requests()` returns only `needs_person` and `urgent`, urgent first. The daily sweep sends one nudge on day 14 to `answered` requests under the same limits as the first answer, and closes them on day 28 as `no_reply`, kept two years; a later reply reopens one. Change `ANSWER_DAYS` to 28 (a calendar month can be 28 days). Amend [decision 0005](../docs/decisions/0005-privacy-inbox.md) items 4 and 5, PRIV-501 and the policy's "within 30 days". Tests for each lane rule, the nudge, the close and the reopen.
