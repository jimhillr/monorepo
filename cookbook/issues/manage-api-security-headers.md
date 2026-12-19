---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

The management Worker's `/api/*` answers (`manage_worker/src/lib.rs`) set only `content-type` and `cache-control: no-store`. `manage/public/_headers` applies to static assets only, never to responses the Worker makes, so the API's JSON has no `X-Content-Type-Options: nosniff`, `Strict-Transport-Security`, `Referrer-Policy` or `X-Robots-Tag`, unlike every page beside it. Add them in one place in `api.rs` (a `headers()` list the Worker copies, tested natively) and check them in `manage_worker/tests/e2e.rs`. Low impact today (the API returns only the caller's own subject), but it should be right before the editor's write routes land. $0. Found by the [risk audit 2026-12-19](../docs/audits/2026-12-19-cookbook-risk.md).
