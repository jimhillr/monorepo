# forge decision 0022: the gate signs each landing once, with one SSH key

- Status: Accepted (Jim approved #2103, 2026-12-24).
- Date: 2026-12-24
- Deciders: Jim
- Asked by: Jim, 2026-12-24 05:50 UTC: "I just noticed commits are unverified
  from our bot. We likely need to resolve that." Then: "I prefer some way to
  sign commits that doesn't require a round trip to github", and "signing
  should be possible once and have both forges respect it."
- Changes: [0010](0010-generated-changes.md) point 8 (how the gate signs) and
  [0005](0005-machine-identities.md) point 3 (the gate's address).

## Context

The gate builds each commit on main itself, so both forges get the same
bytes and SHA. It never signed them: the last 60 commits before this record
carry no signature.

A forge shows Verified only when the key is on an account that has confirmed
the committer's email. A GitHub App can't hold a key. GitHub signs an App's
commits itself only when the App sends no author, committer or signature, so
the commit would have to be made at GitHub first.

## Decision

1. **One Ed25519 SSH signature** in git's `gpgsig` header, made by the gate
   (`forge/commit/src/sign.rs`) before it pushes the same bytes to both
   forges. The committer is `jimhillr-gate <jimhillr-gate@jimhillr.com>`,
   named exactly as the App (Jim, 2026-12-24).
2. **The private key lives only in the Worker** `jimhillr-forge-merger`, as
   `GATE_COMMIT_SIGNING_KEY`. Infra Mint makes it after Jim approves the run.
   Nobody sees it, and it is in no repository, state or agent session.
3. **The public key goes on two accounts**, for signing only: Jim's own on
   GitHub, and the gate's own on GitLab (Jim's if GitLab doesn't let the
   gate's hold it). Jim offered his account and doesn't want a GitHub
   machine account.
4. **One exception to "Jim is never the committer".** GitHub shows Jim's
   account as the committer of what the gate lands. The commit still names
   jimhillr-gate, and Claude stays the author.
5. **The address forwards to Jim only until both forges confirm it**, then
   the forward goes, because a confirmed address can receive password resets.
6. **Off until proven.** `SIGN_COMMITS` stays `0` until a signed sample
   commit shows Verified on a branch on both forges. With no usable key the
   gate lands unsigned and logs an error, so a lost key can't stop every
   merge, its own fix included.
   *2026-12-25:* the sample is Verified on GitHub. GitLab judged it before
   the key was on the gate's account, and keeps its first verdict for a
   commit, so there the first signed landing is the proof. If GitLab doesn't
   show it as Verified, `SIGN_COMMITS` goes back to `0`.

History isn't rewritten: older commits stay unsigned.

## Post-quantum

This signature is classical, an exception under
[risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md).
GitLab documents `ssh-mldsa44-ed25519` signing keys; GitHub reportedly
refuses them (community reports, December 2026). A commit has room for one
SSH signature that both must accept. Decision 0010's ML-DSA-65 trailer stays
the post-quantum half ([issue](../../issues/gate-signs-main-commits.md)).
Move to the hybrid key when GitHub takes it.

## Options

| Option | Money a month | Verdict |
| --- | --- | --- |
| One SSH key on existing accounts (chosen) | $0 | Documented on both forges, one signature |
| GitHub makes and signs the commit | $0 | A round trip to GitHub, the author becomes the App, and GitLab doesn't know GitHub's key |
| S/MIME from a public CA | Not priced | Unproven on both forges, and the certificate must be renewed |
| Decision 0010's 15-minute certificates alone | $0 | The forges don't know our CA, so most likely Unverified |
| A GitHub machine account | $0 | Jim doesn't want one |

## Cost at scale

$0 now, at 5x and at 100x: signing takes no calls and no vendor.

## Downsides

- The key is long-lived. A thief could sign commits that look verified as
  the gate, and probably under the other confirmed addresses of the account
  that holds the key. They could not push, approve or sign in with it.
- Rotating needs Jim to add the new public key by hand.
- The badge proves the gate signed, not that a change was reviewed. The
  `Approved-by:` trailers and the gate's own checks still do that.
