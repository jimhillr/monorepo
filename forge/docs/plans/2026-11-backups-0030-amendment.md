# Amendment to the backups plan (decision 0030, PR 996)

Apply this to PR 996 (now hidden because of the GitHub suspension) or a follow-up PR once GitHub is back.

Jim, 2026-11-28 16:17 UTC: "I think if we have all this mirroring we probably done need the #5 offline copy."

Changes:
- Drop the 90-day offline repo copy: the `offline-backup-copy` settings check, the runbook, and its part in BACK requirements.
- The repo's copies off GitHub are now:
  - the gate's mirrors of main on GitHub, GitLab and the self-hosted host (decision 0033);
  - nightly age-encrypted `forgejo dump` archives in an R2 bucket with a bucket lock: 30-day dailies and 1-year weeklies (forge decision 0002, chosen by Jim on 2026-11-28).
- The recovery point for main is now 0 (it was up to 90 days). For other branches and PR discussion it's up to 24 hours.

Remaining weak spot, and its mitigations: every copy is online. A compromised token or bad sync could hit them all at once. Mitigations:
- append-only mirrors that reject force pushes and deletes on main, checked by conformance;
- a push-only token per mirror;
- a put-only R2 token, with bucket locks so nothing can be deleted during the lock period;
- a weekly restore drill;
- an alert when mirror SHAs drift.
