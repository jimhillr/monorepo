# forge decision 0016: any runner may supply signed CI results; the gate trusts them by tier

- Status: Proposed (waiting on Jim)
- Date: 2026-12-20
- Deciders: Jim
- Asked by: Jim, 2026-12-19 23:59 UTC: "Maybe we have a centralized API
  that can be called with results so that any runner can supply results
  for any commit sha and the gate will honor it."
- Plan: [Run CI once](../plans/2026-12-run-ci-once.md)
- Amended by: [forge decision 0017](0017-the-gate-starts-the-run-it-trusts.md)
  (Proposed): if Jim accepts it, tier B results in point 3 become hints
  that never move main, and point 4 (revocation) is dropped.
- Number: 0015 is taken by the open PR that moves the relay into forge;
  renumber this one if that changes.
- Related: forge [0004](0004-ci-changes-through-domain-review.md),
  [0006](0006-prebuilt-ci-tools.md), [0009](0009-private-github.md),
  [0010](0010-generated-changes.md); standards
  [0040](../../../standards/docs/decisions/0040-ci-speed-and-full-suite.md);
  risk [0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md).

## Context

Lefthook already runs what PR CI runs, and decision 0009 asks that CI
"fails incredibly rarely". Yet every ready change still waits for a forge
run of about 5 minutes, which caps private GitHub at about 13 ready PRs a
day. The plan works through what CI guarantees that lefthook doesn't
(clean tree, pinned tools, complete checks, independence from the author,
fresh base) and how to bind a result to the exact code and history.

## Options considered

1. **Keep forge CI as the only result.** Simple, strongest pre-merge
   guarantee, and the ready-PR cap stays.
2. **Trust any signed result equally.** Fastest, but the author would
   certify its own change, including changes to CI itself.
3. **Signed results by tier, with protected paths and random re-checks
   (chosen).** Most changes land on their author's clean, complete run;
   sensitive changes and a random share get a trusted runner; trunk CI
   still gates deploys.

## Decision

1. **One results API in forge** (Worker, D1, logs in R2) takes a signed
   result per check from any runner and countersigns what it accepts
   (Ed25519 and ML-DSA-65). The gate reads it instead of `CI result`.
2. **A result is bound to commit, tree, merge base, CI definition and
   environment**, and the gate checks the first four against objects it
   reads itself.
3. **Tier A** (forge runners by OIDC token, the Containers seat by
   certificate) is trusted. **Tier B** (`chores ci run` from lefthook: the pinned CLI makes the
   clean checkout, runs every check and posts its version, digest and
   environment with the session's short-lived token; no session
   signature, Jim 2026-12-20) counts only when the run was clean and
   complete, tools match main's pins, the change
   touches no protected path, it wasn't drawn for a re-check, and the
   signer isn't revoked. Otherwise a tier A runner runs only the missing
   checks.
4. **One confirmed mismatch revokes the signer**, re-checks its open
   changes, opens an incident and sets re-checks to 100% until Jim lowers
   them.
5. **Trunk CI is unchanged**: tier A, full suite, gating every deploy.
6. **Phase 1 runs in shadow** and changes nothing until its data shows
   how often author results would have been accepted and right.

## Cost at scale

\$0 a month now and at 5x, about \$5 at 100x (R2 log storage). It cuts
forge minutes, today's tightest limit. Build: about 7 thread days over
five phases. Details in the plan.

## Risk changes

- Worse before merge: an author's result can land an ordinary change on
  main without a trusted run. Bounded by protected paths, re-checks and
  revocation; end users are still protected by the full suite before
  every deploy.
- Better: every landed commit has a kept, signed record of which checks
  ran on which tree, by whom.
- New: the results API and protected-path list guard main, so both are
  protected paths themselves.
