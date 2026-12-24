---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

`auth_sdk_token_check::check` and `check_sign_in` (`signed` in `token_check/src/webcrypto.rs`) fetch the tenant's JWKS whenever a token names a `kid` the cached set lacks, before it looks at the issuer, audience or expiry, so anyone can make a management Worker (`cookbook/manage_worker`, `sparkhill/blue_eel_manage_worker`) call Auth0 once per request with a made-up token. Under `wrangler dev`, 200 requests with an expired token for another issuer and a made-up `kid` caused 201 `fetch` subrequests (Workers' local trace), throughput fell from about 330 to 30 requests a second and p99 rose to 2.06 s; in production that spends the free plan's requests and Auth0's JWKS rate limit, which would lock the curators out (PERF-107, PERF-402 in [rules.md](../../performance/docs/rules.md)). Check `iss`, `aud`, `exp` and `nbf` from the unverified claims before fetching keys (the signature is still checked after), refetch for an unknown `kid` at most once a minute per isolate, and give the fetch a timeout (PERF-401). Add a test per rule. Evidence in the [cookbook perf-budget report](../../cookbook/docs/audits/2026-12-19-performance-perf-budget.md).
