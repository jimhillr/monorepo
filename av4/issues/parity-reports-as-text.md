---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 175
added: 2026-12-26
---

Compare invoices and reports between release 5.12.8 and version 6 as text. Add steps to the plan ([`parity/src/plan.rs`](../parity/src/plan.rs)) that send each of the twenty reports, and an invoice in English, Spanish and French, to a text file through print preview's export, never to a printer; keep the files in the results folder; and compare them line by line (words, amounts, order of rows) in [`parity/src/compare.rs`](../parity/src/compare.rs). Needs the Windows driver and the reports in the port ([reports.md](reports.md)).
