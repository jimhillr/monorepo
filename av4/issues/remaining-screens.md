---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Port AV4
order: 100
added: 2026-12-24
---

Build the remaining screens on the desktop shell, one PR each: Options (AVF-090), Products, Expenses and mileage (AVF-092), Totals (AVF-091), Histories, Search, and Utilities (AVF-093). Each keeps the original's fields, order and wording (AVF-101). Split this file into one to-do per screen when the first is started. Also here: dates to remember (AVF-028) and the housekeeping, region, remembered folders, field lengths, Utilities jobs, histories and summary screens of AVF-094 to 099. The Utilities product import calls `av4_import::product_file` (AVF-073) and still has to ask and say, in the original's order: "Please select a dash option." when neither is chosen; the file dialog "Import Product Information", starting in the folder last used; "<file> Not Found."; "Cannot import from the current database."; `ZIP_MESSAGE` for a ZIP and `NOT_UNZIPPED_MESSAGE` when it could not be unpacked; "Do you wish to Import products from <file> into <database>."; for a file whose products have no campaign, "Enter Campaign Year to assign to this import." and "Enter Campaign Number to assign to this import." (both titled "Set Import Year", starting at the current campaign), with "Import Cancelled." when left; and "Import Complete." at the end.
