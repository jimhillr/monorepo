---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 110
added: 2026-12-24
---

Port the twenty reports (AVF-080 to AVF-084), starting with the customer's invoice (Orders) and the Order Summary, then the rest in the order representatives use them. Each report is an HTML page the app can preview, print and save or email as PDF, Excel, RTF, HTML, text or TIFF (AVF-083). For each, write down the original layout's columns, groups and totals from its `.Dsr` and `.dsx` files (docs/legacy/source-files.md), then test the figures with made-up data. Split this file into one to-do per report when the first is started. The invoice prints only rows marked to print, and the Order Summary has three choices and a not-yet-summarized filter (AVF-082). On the invoice, the row of dashes above the total carries the total row's amount in the original; `order::save` gives it 0, which only a report can show: settle it when the invoice is ported.
