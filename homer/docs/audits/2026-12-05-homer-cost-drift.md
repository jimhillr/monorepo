- Actor: homer
- Audit: cost-drift
- Target: homer

# homer: cost against reality

The homer actor's charter is to make homer's house search accurate while
it stays on RapidAPI's free plan. This audit checked
[docs/cost.toml](../cost.toml), the tech radar and free-tier budgets that
name homer, and every other document that prices homer, against the code
on `main` (`c1c737f`, 2026-12-05) and against
[decision 0001](../decisions/0001-web-ui-data-source.md), accepted on
2026-11-29 with option B (one shared key in a Worker secret, with a hard
cap).

## Since last look

The same as on 2026-11-29. That run was a `requirements-reality` audit, and
none of its five issues has been worked yet: `price-says-what-kind-it-is`,
`contract-fixture-from-documented-response`,
`bathrooms-shown-without-rounding`, `evals-name-every-transcript` and
`count-request-when-reply-is-lost` are all still open, and the code they
describe hasn't changed. `table-driven-evaluate-property` is gone, so that
one was done. Its smaller note that the mission and `cost.toml` should
follow decision 0001 "on the branch that accepts" it didn't happen; it is
finding 1 here.

## Scope

- `homer/docs/cost.toml`, `mission.md`, `roadmap.md`, decision 0001, and
  the six `web-ui-*` issues.
- `homer/src/zillow.rs`, `quota.rs` and `main.rs` for every outside call:
  one host (`zillow-com1.p.rapidapi.com`), one request per run, the quota
  guard before it, and an error (not an unguarded run) when there is no
  place for the quota file.
- `homer/Cargo.toml`: open-source crates only, none a service.
- The RapidAPI rows in `standards/docs/tech-radar.md`,
  `standards/docs/free-tiers.md`, `standards/radar/limits.toml`,
  `standards/radar/detectors.toml`, `standards/settings.toml` and
  `standards/docs/secret-rotation.md`, and row 15 of
  `reliability/docs/vendors.md`.
- `cost check --projects homer`: 0 findings.

## Findings

1. **Cost docs still describe "bring your own key".** `cost.toml` says
   "The user supplies the key" and "run by hand only"; the mission says
   lookups use "their own free RapidAPI key, never ours" and that there is
   no server-side key; free-tiers.md says "a key the user supplies".
   Decision 0001 chose the opposite, and says the shared quota runs out
   at 5x to 100x users. Fixed by
   [PR 1158](https://github.com/jimhillr/monorepo/pull/1158) (the issue file was dropped at harvest).
2. **The free quota is a number nobody wrote down.** `limits.toml` has no
   `free` for `rapidapi_requests_per_month` and `cost.toml` no usage, so
   `cost check` passes without being able to check anything, and the
   lookup cap's "80% of the free quota" has nothing to take 80% of.
   Whether the free plan hard-stops or bills overage isn't recorded either.
   Issue: [record-rapidapi-free-quota](../../issues/record-rapidapi-free-quota.md).
3. **Decision 0001 has no `## Cost at scale`.** Its table counts users,
   not projects, has no Claude effort, and prices projects only for the
   option not chosen. Fixed by
   [PR 1158](https://github.com/jimhillr/monorepo/pull/1158) (the issue file was dropped at harvest).
4. **The lookup cap needs Turnstile, which decision 0020 turned down.**
   Standards decision 0020 rejected Turnstile ("loads a script from
   another site"), and Turnstile has no radar blip, so it is outside the
   approved list and the cost check. Fixed by
   [PR 1158](https://github.com/jimhillr/monorepo/pull/1158) (the issue file was dropped at harvest).
5. **Durable Objects have no free limit in the radar.** homer's cap plans
   one; the gate and the secrets broker already run one. `limits.toml`,
   `free-tiers.md` and the detectors don't count them, so every decision
   just says "included in Workers Free". Issue:
   [durable-objects-not-in-radar](../../../standards/issues/durable-objects-not-in-radar.md).
6. **The vendor register's fallback would break decision 0001.** Row 15
   says to "keep what was fetched as committed files"; decision 0001 and
   Zillow's terms say no Zillow data is kept beyond test fixtures. Manual
   entry is the fallback decision 0001 already has. Issue:
   [homer-housing-fallback-keeps-no-zillow-data](../../../issues/homer-housing-fallback-keeps-no-zillow-data.md).

## Smaller notes

- The radar row and the CLI agree: one request per run, nothing
  scheduled, and FT-002 still holds (no workflow names `RAPIDAPI_`).
- `settings.toml`'s `rotate-rapidapi-key` and the secret-rotation row say
  the key "lives outside GitHub, on your machine". Once the lookup ships
  the same key is also a Worker secret; the
  [shared-key lookup](../../issues/web-ui-shared-key-lookup.md) issue
  already says to add that row, but rotation must then change both places
  at once, or the CLI and the site will hold different keys.
- The CLI's guard runs to the last request (`remaining > 0`), while the
  site's cap will stop at 80%. Both read the same headers, so the CLI can
  spend the 20% the site holds back. That costs nothing on a hard-stop
  plan; finding 2 decides whether that is true.
- `docs/roadmap.md` still lists #921 and #962 as open PRs.

## Already tracked

- `cost.toml` and `threat.toml` updates when each web phase ships: the
  [manual scorer](../../issues/web-ui-manual-scorer.md),
  [lookup cap](../../issues/web-ui-lookup-cap.md) and
  [shared-key lookup](../../issues/web-ui-shared-key-lookup.md) issues.
- The five open issues from the
  [2026-11-29 report](2026-11-29-homer-requirements-reality.md).

## Not checked

- RapidAPI's pricing page and the account's plan: rapidapi.com was not
  reachable from the audit sandbox, and no agent may use the key (FT-002).
  The `rapidapi-free-plan` settings check is Jim's.
- Cloudflare usage: homer has nothing deployed yet.
