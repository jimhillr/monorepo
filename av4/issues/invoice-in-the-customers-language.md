---
kind: todo
priority: priority
tags: [agent-generated]
epic: Port AV4
order: 57
added: 2026-12-24
---

Print the invoice in the customer's language (AVF-128): look up each of the 55 worded items in `translations` for the customer's language, use the male wording where there is one and the customer is a man, format dates with key 1, and leave an English customer's invoice as it is. Add the Language tab to Options to change the words. The words are in docs/legacy/translations.md; which letter 5.12.8 stores for a man is not known yet (a new customer is F).
