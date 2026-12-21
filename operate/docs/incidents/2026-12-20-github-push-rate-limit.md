# GitHub rate limits every relay push (2026-12-20)

- Status: mitigated
- Severity: SEV3
- Opened: 2026-12-20 19:20 UTC, by Jim (no checks on PR 1786) and threads blocked on pushes
- Resolved:
- Commander: thread "Investigate GitHub rate limiting on pushes"
- Systems: secret management relay (secrets/service), GitHub, GitHub Actions

## Summary

From about 19:02 UTC GitHub answered every git push from the relay with 429 and a 5-minute wait, so at least four threads couldn't push to GitHub PRs. GitLab pushes kept working, and new branches went there automatically. Separately, [PR 1786](https://github.com/jimhillr/monorepo/pull/1786) had no CI runs, most likely because of a merge conflict with main, which makes GitHub start no `pull_request` run and show no error.

## Impact

- End users: none.
- Delivery (merges, CI, deploys): pushes to GitHub-recorded branches stopped (PR 1760 conflict fix, Cookbook shopping list, PR 1786 edit, Gypsy follow-up). Landing on main and deploys were not affected as far as seen.
- Money: none.
- Jim's time: noticed PR 1786 had no checks; no steps asked of him.

## Timeline

All times UTC.

| Time | What happened |
| --- | --- |
| 17:49 | PR 1785 lands, changes `standards/docs/decisions/README.md` |
| ~17:55 | PR 1786 pushed as a draft; its CI run is skipped (draft) |
| 18:04 | PR 1789 lands, changes `standards/docs/glossary.md` and `audits.md` |
| ~18:05 | PR 1786 marked ready and gets a glossary commit; GitHub starts no run |
| ~19:02 | First 429 on a relayed push; stops then extend 5 minutes at a time |
| 19:20 | `/mint` shows the stop reason: GitHub's HTML rate-limit page, `retry-after 300`, no request id or rate-limit headers |
| ~19:25 | The stop ends; this change's push to GitHub is accepted |
| 19:30 | Relay fix and lasting-fix issue opened as this change |

## Root cause

1. Why couldn't threads push? GitHub answered the relay's git requests with 429 (measured).
2. Why 429? The answer carried GitHub's HTML rate-limit page with no `x-github-request-id` or `x-ratelimit-*` headers, unlike App and token limits, so it came from GitHub's front door (estimated).
3. Why would the front door limit a handful of pushes? It most likely keys on client IP, and Cloudflare Workers share outgoing IPs with other customers (estimated; not documented by GitHub).
4. Why did the stop keep extending? Each time it lifted, waiting threads pushed again and drew a new 429; a fetch on a push URL could also reach GitHub during a stop (measured in code).
5. Why did PR 1786 have no CI? A merge conflict with main stops GitHub creating `pull_request` runs (estimated; the SEO thread is checking).

## Contributing factors

- The relay sends pushes over git smart HTTP from shared IPs, where the limit and its owner are invisible.
- GitHub shows nothing on a PR when it skips runs for a conflict.

## What went well

- The stop reason kept from PR 1761 showed the forge's own answer without Worker logs.
- Routing sent new branches to GitLab automatically.

## What made it harder

- No request id, so GitHub support has nothing to quote.
- Two unrelated problems at once looked like one.

## Playbook used

None needed from Jim.

## Follow-ups

| Issue | Owner project | Status |
| --- | --- | --- |
| Relay pushes to GitHub through its REST API ([`github_push.rs`](../../../secrets/service/src/github_push.rs)); the gate holds leases after a git 429 instead of retrying every 2 minutes | secrets, forge | in review |
| [relay-github-429-cause](../../secrets/issues/relay-github-429-cause.md) | secrets | open, updated |
| Fetches on a push URL respect a stop (PR 1792) | secrets | done |
| The gate's GitHub git moves to the REST API ([`github_api.rs`](../../../forge/merger/src/github_api.rs)) | forge | done |
