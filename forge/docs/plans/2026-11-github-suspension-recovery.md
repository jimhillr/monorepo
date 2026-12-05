# GitHub suspension recovery and second git host

- Date: 2026-11-28
- Requested by: Jim
- Full report with tables: https://claude.ai/artifact/YYP7cHxwkhW9MW7oBp9CbY

## Traffic we created

| Activity | Amount | Basis |
| --- | --- | --- |
| Threads | 303 (25 to 28 Nov) | Measured |
| PR and issue numbers | #553 to #1008 (456) in about 62 hours | Measured |
| PRs by jimhillr-agt | 400 to 450, about 155 to 175 a day | Estimated |
| Commits pushed | 2,000 to 3,500 | Estimated |
| Other write calls | 3,000 to 6,000 | Estimated |
| Workflow runs | 10,000 to 30,000 | Estimated |
| jimhillr-reviewer approvals | 0. The account was never shown to exist. | Estimated |

## Likely causes

1. Bulk volume from one account. GitHub's Acceptable Use Policies ban "excessive automated bulk activity".
2. Hourly bursts of 5 threads on top of a no-cap rule. The suspension came 11 minutes after a burst.
3. Repeatedly hitting secondary rate limits (80 content writes a minute, 500 an hour).
4. PR approvals posted by the machine account.
5. Heavy Actions load: 5 to 10 runs per push, and crons every 15 minutes.

## Decisions Jim made on 2026-11-28

- He sent the appeal at about 15:30 UTC.
- Hard write budgets per host and agent account: at most 5 threads touching a host at once, 20 new PRs a day (30 on GitLab since 2026-11-29) and 150 writes an hour, with a full stop on any rate-limit response. The hourly credit-window task is disabled.
- Auto-approval moves to a GitHub App. No second machine account, because GitHub allows only one free machine account per person.
- GitLab.com becomes the warm standby mirror.
- No Azure and no AWS.
- RunOnFlux is approved as a vendor for the self-hosted forge.
- Diffinery and Forgejo-on-Flux go head to head in phase 0.
- The 90-day offline copy is dropped (see the backups amendment), and locked R2 backups replace the nightly GitLab backup.
- Source-control decisions 0001 and 0002 accepted (17:09 UTC).
- This work becomes the `forge` dev-platform project, with a long-term roadmap.

## Hosts compared

| Host | Verdict |
| --- | --- |
| GitHub | Keep. Dev-platform stream, 20 PRs a day. |
| GitLab.com | Standby now, then the tech-platform stream. Free tier: 400 CI minutes, no required approvals, no push rules, no protected environments. Gaps covered by decision 0001. |
| Self-hosted Forgejo (FluxCloud) | Third host and product stream, about 150 PRs a day, with no third-party bulk limits |
| Diffinery (on our Cloudflare account) | Challenger in phase 0 |
| Entire | Watch list |
| Codeberg, SourceHut | Excluded. They ban mostly AI-written projects (July and September 2026). |
| Bitbucket | Excluded. 50 CI minutes, and the same exposure to bulk-use terms as any public host. |
| Azure DevOps, AWS | Excluded by Jim |
| Cursor Origin | Excluded. It isn't independent of GitHub. |
| Cloudflare Artifacts | Storage only |

## Terms rules for agents

- One machine account per host. Never create an account to get around a suspension.
- Never use several accounts or namespaces on one host to multiply its quota.
- Never move work to a public host because another host's budget ran out or it rate-limited us. Failover is only for a host that's down or blocked.

## Appeal text

The appeal Jim sent is in the report, under "Appeal message".
