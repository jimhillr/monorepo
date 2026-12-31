---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Account IDs, not emails (standards 0056)"
order: 30
added: 2026-12-24
---

Step 1 of moving Blue Eel off stored emails: [standards decision 0056](../../standards/docs/decisions/0056-account-ids-not-emails.md). After [the library part](../../product_db/docs/user/README.md#requests-and-invitations) and [the lookup](../../auth_sdk/account/README.md#looking-up-an-email). It only adds.

- Migration: a nullable `name` on `blue_eel_access_requests` and `blue_eel_grant_requests`, and a nullable `label` on `blue_eel_appointments` and `blue_eel_access_grants`.
- Asking for access, and asking a guardian to share, take an optional "What should they call you?" and say who will see the name and email. Both stay on the request, whose row is still deleted when it closes; test that for approved, declined, withdrawn and out of time.
- Approving asks for a label, starting from the name. An admin or guardian can edit it later. **Show current email** looks it up.
- Finding an expert by a typed email, and every guardian notice, use the lookup. A notice names the label.
- Read the new places first and the old columns only when the new are empty; keep filling the old ones, so the version before still works.
- The access tables' code is the shared roles library's (`auth_sdk/authz` and `auth_sdk/access_ui`, or wherever it has moved), which already keeps names and labels and no email (AUTH-011). Blue Eel uses its old shape, `Names::Emails` (`D1Store::with_emails`), whose pages have no labels. This step adds a way to write both, Blue Eel's migration, and everything that is Blue Eel's own.
- Update `docs/privacy/learner-notice.toml`, `restore/replay-deletes.sql` and the user guide. Before and after screenshots in the PR.
