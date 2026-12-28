# 0010. Check the ID token ourselves, on the fixed `rsa` crate

- Status: Proposed (Jim decides by reviewing the pull request that adds it)
- Decided by: Jim
- Date: 2026-12-27
- Replaces: the recommendation in
  [OAuth2 vs OpenID Connect Research](../oauth2_vs_openidconnect_research.md)

## Context

`openidconnect` ran the browser and native sign-in. Its latest release,
4.1.0, needs `rsa` 0.9, which has a timing flaw
([RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html),
fixed in 0.10.0). We only check signatures with a public key, which that
flaw doesn't touch, but the alert stays open in every product that signs in
through `auth_sdk`, and an alert that is always on hides the next one. No
release of `openidconnect` on the fixed crate exists, and a dated ignore
would hide the alert rather than fix it.

The library did two jobs: the sign-in steps (PKCE, `state`, the code
exchange) and the check of the ID token that comes back.

## Options

| Option | Compressed download, the check alone | Notes |
| --- | --- | --- |
| A. Wait, or ignore the alert | None | Nothing is fixed, and no date is known |
| B. `jsonwebtoken` 12 for the check | 289 KB | Checks no nonce, accepts extra audiences and 60 seconds past expiry unless told otherwise, and panics if two crypto backends are built in |
| C. Our own check on `rsa` 0.10 | 45 KB | About 460 lines we own, comments included: 270 for the check and 190 for fetching the keys |

Sizes are of a small WebAssembly program that only checks one RS256 token,
built for size with link-time optimization (973 KB and 122 KB before gzip),
measured 2026-12-27.

## Decision

Option C.

1. `oauth2` 5 runs the sign-in steps. `openidconnect` was built on it, so
   PKCE, `state` and the exchange are the same code as before.
2. `src/id_token.rs` checks the ID token. The signature arithmetic is the
   `rsa` crate's; we never write our own. What we own is reading the token
   and comparing its claims.
3. `src/discovery.rs` reads the provider's discovery document and keys. It
   accepts only a 200 answer with a JSON content type, whose issuer is
   exactly the one configured.
4. Every check the old library made is kept: signature, issuer, audience
   (our client and no other), expiry with no leeway, nonce, and header
   types and extensions we don't know. The native client follows no
   redirects.
5. It is stricter in these places: only RS256, which is what our tenant
   signs with; keys of at least 2048 bits; a subject that isn't empty; and
   a header and claims that are JSON objects written in one way only.
6. `src/id_token/tests.rs` gives each check a bad value and expects a
   refusal. Cookbook's and Cahokia's browser tests do the same for five bad
   tokens in the real browser build.

As before, `auth_time` isn't checked here: the servers check it
(`token_check`).

## Cost at scale

| | Money a month | Limit |
| --- | --- | --- |
| Now | $0 | None: the check runs in the person's browser |
| 5x | $0 | Same |
| 100x | $0 | Same; the keys are fetched from Auth0 on each page load, as before |

## Downsides

- **We own security code.** A mistake in it could let in a forged sign-in,
  and nobody outside this repo looks for one. An independent review of it
  before release found no way to get a forged, foreign, expired or replayed
  token accepted. Any change to `src/id_token.rs` needs the same care.
- **One unmaintained crate stays.** `oauth2` still brings in `chrono`
  (RUSTSEC-2026-0543), as it did under `openidconnect`. It has no known flaw
  and is tracked in
  [Cahokia's advisories to-do](../../../cahokia/issues/untracked-dependency-advisories-2026-11-29.md).
- **A provider that signs with anything but RS256 is refused**, at
  discovery, with a clear error. Moving to one means adding its algorithm
  here first.
- **What a browser accepts isn't what a server trusts.** This check decides
  whose name the app shows. Servers check the access token themselves.

## When to look again

If `openidconnect` releases a version on `rsa` 0.10 or newer, compare it
with this code.
