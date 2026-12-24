---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "A better first sign-in (auth_sdk 0009)"
order: 50
added: 2026-12-24
---

Make every product hold back what a limited account must wait for, items 5, 7, 10 and 13 of [decision 0009](../docs/decisions/0009-first-sign-in-says-what-happened.md), before the Action stops refusing.

- In `auth_sdk` (and the design system where the look lives): the one-line notice with **Send it again**, and the **Confirm your email to carry on** page with **Send it again** and **Delete this account**.
- Product by product, list every route and screen that takes a signed-in token and say which column of item 5's table it is in. Anything in the right column refuses a token without a verified email, with a test. Products to walk: Blue Eel ([its own to-do](../../sparkhill/issues/blue-eel-first-sign-in-limited.md)), Cookbook and its management pages, Cued, Bear Down, the feedback Worker and its staff inbox, the sponsor portal, www's sign-in at the edge.
- No mail but the confirmation mail goes to an unconfirmed address: check each sender in [email.md](../../standards/docs/email.md).
- Nothing addressed to an email (invitation, grant, appointment, flag) is shown, counted or attached for a token without that verified email.
- Each product shows item 1's card from [the first step](first-sign-in-1-say-what-happened.md) in place of its own catch-all, starting with [`cookbook/manage/src/session.rs`](../../cookbook/manage/src/session.rs).
- Each product tells the account service when it sees a limited or confirm-only token, and when it sees a full one for an account it reported (item 9).
- **People and access** in `auth_sdk_access_ui` gains **Unconfirmed accounts** (item 10): a count and a row per account seen in this product with the day it was made, whether it was reminded and the day it will be removed. No email, no buttons. Only the product's admin sees it.

One pull request per product, so they can run side by side.
