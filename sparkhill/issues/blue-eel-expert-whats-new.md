---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Expert feedback / Phase 3: what's new"
order: 30
added: 2026-12-22
---

Show experts and the admin what changed since they last looked, so feedback doesn't sit unanswered. Experts visit now and then, and nothing in the app says that a question was added, an answer or reply came in, or a note they wrote was taken up or done in a new version.

Keep, per signed-in account, the time they last opened each of **Questions** and **Feedback** (one D1 row per account and view, through `product_db`). Show a count beside each in the left bar (such as **Questions 2 new**), mark new items in the lists, and on the admin's pages extend the existing "people are asking for access" note to say how many new answers and notes wait for them. In the app only: no email and no push, so nothing reaches an expert outside Blue Eel. A reload or sign-out keeps the marks, since they are on the server. Tests in the Worker and the experts' views, and the [experts' guide](../docs/user/experts.md). About 1 session, $0.
