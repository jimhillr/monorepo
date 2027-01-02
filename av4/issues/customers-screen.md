---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 80
added: 2026-12-24
---

Build the Customers screen (AVF-025, AVF-101) on the desktop shell: the customer list with its sort and status filter, and one customer's details on the original's tabs (names, two addresses, phones, email, status, discount, own tax rates, brochures, points, delivery notes, business helper settings, notes, dates to remember). The original is `Av4_Customer.Frm`; its help pages show the layout. Needs the desktop main window.

The payments part's rules are in `av4_core::payments_tab` and `av4_core::payments`; the screen calls them. Left for the screen: the "Auto Enter Payment Negative Sign" box, kept in `AV4.INI` and starting unticked, and a message when `pay_in_full` left an order out.

Two things to settle:

- On the 5.12.8 demo, see what Pay In Full does for an order that already has a payment numbered 1. The 5.8.30 source numbers its payments from 1 every time, so that order stopped with the error box and got no payment; the port leaves it out the same way.
- Jim decides whether AVF-064 should say that "whatever sign was typed" holds only with the "Auto Enter Payment Negative Sign" box ticked. Unticked, a payment typed as 20.00 is stored as +20.00, as in the original.
