---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 81
added: 2026-12-26
---

Port the rest of the payments part of the [Customers screen](customers-screen.md), which `av4_core::payments` does not have yet. The original is `Av4_Customer.Frm` and `AV4_Payments.bas`. Found by the [second white-box pass](../docs/reviews/2026-12-26-white-box-review-second-pass.md).

- **Paid in full** (`cmdPaymentInFull_Click`): one payment for each order of the shown campaign, each for that order's total times -1, of type "PAID IN FULL", dated today. The original numbers them 1, 2, 3 from nothing, whatever payments the customer already has; see on the 5.12.8 demo what it does when number 1 is taken, and do the same.
- **The "Auto Enter Payment Negative Sign" box.** `payments::stored_amount` has the rule. The box's setting is kept in `AV4.INI` and starts unticked, so until someone ticks it a payment typed as 20.00 is stored as +20.00. AVF-064's wording ("whatever sign was typed") describes the ticked box only: Jim decides whether the requirement should say so.
- **The previous balance list** (`cmdPreviousBalance`): one line for each campaign from the customer's first order year on, as "Year:Y / C#:N / $amount".
- **The order number of a payment** is checked against the customer's orders ("Invalid Order Number").
- **A new row in the payments grid** starts with the original's values: today's date, the shown year and campaign, the next sequence number.

Test each with made-up customers and payments.
