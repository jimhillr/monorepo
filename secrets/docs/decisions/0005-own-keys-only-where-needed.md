# 0005. Our own encryption keys only where a vendor's encryption isn't enough, a plain record beside everything we keep, and never a key whose loss loses data unless it is archived first

- Status: Proposed (Jim decides by approving the PR that adds this record)
- Date: 2026-12-22
- Deciders: Jim
- Asked by: Jim, 2026-12-22: "How are we handling encryption keys? It's a
  pretty big disaster if we lose a key and can decrypt data". On the
  first draft (paper shares): "I know aws has kms for assisting with
  encryption keys. Does cloudflare have something like this? I don't like
  the paper print out option. A separate archive of keys elsewhere seems
  reasonable, but we need to be careful that a key in the archive can
  never be deleted if it is still need to decrypt. We likely need an audit
  trail of what a key was used to encrypt and a key should only ever be
  used to encrypt a single thing." Then: "This begs the question, if no
  kms exists on cloudflare how does it encrypt[e] in transit and at rest.
  Maybe we don't need to manage any of this if cloudflare is doing it for
  us"
- Number: project-local, after [0004](0004-mint-and-approve-in-pane.md)
- Changes: rule 15 of [secrets/AGENTS.md](../../AGENTS.md) ("a key lives
  only in its target secret; lost means rotate") gets one exception;
  [reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)
  items 2, 3 and 7 (our own backup key) and the
  [encrypt-user-fields-with-our-key](../../../risk/issues/encrypt-user-fields-with-our-key.md)
  to-do
- Builds on: the [encryption audit of 2026-12-09](../../../risk/docs/audits/2026-12-09-encryption-at-rest-and-in-transit.md),
  [risk decision 0002](../../../risk/docs/decisions/0002-post-quantum-cryptography.md)
  (post-quantum where feasible), [reliability decision 0002](../../../reliability/docs/decisions/0002-two-saas-one-self-hosted.md)
  (two SaaS seats and one self-hosted)

## Context

### What Cloudflare already does for us

Cloudflare encrypts everything it stores (D1, R2, KV, Durable Objects,
Secrets Store) with AES-256 under keys it makes, holds, rotates and never
loses, and it serves every request over TLS, with post-quantum key
exchange for browsers. It has no KMS for customers because it doesn't
need one for that: its keys are its job. GitHub, Backblaze, Auth0 and
every other vendor we use do the same in their own stores. We manage no
key for any of that, and can't lose one.

What a vendor's own encryption does **not** cover is anyone who can read
the data the way we do: a leaked token or a compromised Worker or CI job,
a bug that returns rows it shouldn't, the vendor's staff or a legal demand
made to the vendor, and anything we put somewhere public. Only a key the
vendor never sees covers those. That key is ours to keep, and if it is
lost, so is what it sealed.

### Where we encrypt with our own key, on 2026-12-22

| Where | Why Cloudflare's encryption isn't enough there | If our key is lost | Recommendation |
| --- | --- | --- | --- |
| Sealed grants (`SPARKHILL_AUTHZ_OPEN_KEY`, [auth_sdk 0001](../../../auth_sdk/docs/decisions/0001-roles-in-the-repo-sealed-grants.md)) | They are committed to a **public** git repo, so without our key anyone could read who holds which role | Grants are re-made from Auth0 by PR, about an hour. Nothing is lost | **Keep our key.** It is a credential in practice: lost means reseal |
| OpenTofu state (`TOFU_STATE_PASSPHRASE`) | Little: state holds no secret values (IAC-002), only config that is mostly in the repo already. It guards against the state Worker's read password leaking | State is rebuilt with `tofu import`, about a day; old versions are lost | **Keep it** (already built, no cost), but treat as rebuildable: no archive |
| Blue Eel's kept consent forms (sealed today to the authz key; [`SPARKHILL_DATA_OPEN_KEY`](../../../standards/docs/runbooks/data-keys.md) planned) | A leaked Blue Eel deploy token, Worker or database read would show the forms. But that same leak already shows the rest of Blue Eel's database (learners, guardians, practice), which relies on Cloudflare alone | **The forms are gone**, and they are the proof a guardian consented. None are kept yet (`LEARNER_SHARING` is off) | **Rely on Cloudflare**: keep forms in D1 like the rest of Blue Eel's data, drop the planned data key, and keep them in the backups. Loss then needs Cloudflare to lose data, which the backups cover |
| D1 backups ([reliability 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md), not built; `BACKUP_AGE_IDENTITY` not made) | In R2, nothing beyond Cloudflare's own encryption. At a second vendor (the second seat), our key keeps that vendor to ciphertext | **Every export is unreadable**, the one thing backups must never be. The design keeps the key only in Cloudflare, so losing Cloudflare loses originals, backups and key together | **Rely on each store's encryption**: R2's and the second seat's (Backblaze B2 encrypts at rest the same way). No backup key, so no key can lose the backups |

Two more keys are not data keys and stay under rule 15: the Android
release key (testers reinstall once) and every API credential.

### A trap in Infra Mint

Infra Mint makes a credential whenever its secret is **missing from a
target**, and writes the same new value to every target
([infra/src/mint/mod.rs](../../../infra/src/mint/mod.rs)). For an API
credential that heals itself. For a key that seals something, it silently
replaces the key: if the `production` secret were ever deleted, or a
declaration moved a target (as
[infra/issues/authz-key-own-environment.md](../../../infra/issues/authz-key-own-environment.md)
plans for the grant key), every sealed grant would stop opening until
resealed. Cheap for grants; it would be loss for anything we couldn't
rebuild.

## Options considered

| Option | Keys whose loss loses data | Protects against a leaked token or the vendor | Money now |
| --- | --- | --- | --- |
| **A. Own keys only for public places (grants) and what is already built (state); forms and backups rely on vendor encryption** (chosen) | none | for grants; not for forms and backups, the same as the rest of our user data | $0 |
| B. Own keys for forms and backups too, archived at a second vendor: each key sealed to a Google Cloud KMS X-Wing key (AWS and Azure are ruled out; Cloudflare has no KMS), kept under Backblaze B2 compliance locks no one can shorten, with a ledger of what each key sealed | none, once archived | yes | about $0.12 a month on a card, two new vendors, 6 PRs |
| C. Offline recovery key in paper shares (first draft) | none | yes | $0; Jim declined it |
| D. Today's plan unchanged | the forms key and the backup key | yes | $0 |

B is the right design the day a product keeps data so sensitive that a
leaked token must not read it, and it is kept below as the rule for that
day. Today no product does: Blue Eel's forms are no more sensitive than
the learner data beside them, which already relies on Cloudflare.

## Decision

1. **Vendor encryption is the default.** Data at rest relies on the
   store's own encryption, and data in transit on TLS. We add our own key
   only where the threat needs it: data in a public place (git), or data
   a product's threat model says must stay unreadable to someone holding
   our tokens or to the vendor.
2. **Blue Eel's consent forms are kept as plain files in Blue Eel's D1**,
   protected like the rest of its data: Cloudflare's encryption, the
   per-project deploy token, the Worker's access checks and the history of
   who opened each form. The planned `sparkhill-data-key` is dropped
   before it is made, and the risk
   [to-do for our own field keys](../../../risk/issues/encrypt-user-fields-with-our-key.md)
   now waits for the first product whose threat model asks for it.
3. **Backups carry no key of ours.** Each export is compressed and
   uploaded over TLS to private, locked buckets whose vendors encrypt at
   rest (R2 now, the second seat later). Losing any one vendor leaves a
   readable copy.
4. **Our own keys that remain are rebuildable.** The grant key (reseal
   from Auth0) and the state passphrase (`tofu import`) are recorded as
   such, with their rebuild steps, in their runbooks (the
   [authz keys runbook](../../../standards/docs/runbooks/authz-keys.md)
   and `infra/README.md`).
5. **Infra Mint never silently replaces a key that seals something.**
   Every `authz-key`, `data-key` and the state passphrase is marked
   `seals = true`; for those, a missing secret or a moved target fails
   the run with the rebuild or move steps instead of making a new key.
   Moving one copies the value through a sealed hand-off between two jobs.
6. **Plan for losing a key anyway: a plain record beside everything we
   seal or keep** (Jim, 2026-12-22: "always store in the database the
   fact that a consent exists and a ref to it so at least if we lost the
   form we'd have a record that it was signed at some point"). Whatever
   protects a kept thing, its database row says in plain, readable
   columns what it is, who it concerns, who did it, when, under which
   version of the wording, and the SHA-256 of the thing itself, so losing
   the thing (or a key that sealed it) still leaves proof it existed and a
   way to check any copy that turns up. An append-only history event
   records the same facts and outlives the row. Per kind:
   - **Consent forms:** the row already keeps the form id, learner,
     guardian, expert or educator, method, confirmed-at, file type, size
     and SHA-256 ([tables.rs](../../../sparkhill/blue_eel_manage_worker/src/grants/tables.rs));
     it gains the version of the consent form's wording, and the history
     event "consent confirmed" carries the same columns and the SHA-256.
   - **Grants:** the grant file's name and its commit (who approved,
     when) are plain; only the person's Auth0 id is sealed.
   - **Backups:** a plain manifest per export (database, time, row count
     per table, SHA-256), in both stores.
   - **State:** the state Worker already keeps each version's stack,
     number and time in plain columns.
7. **The rule for any future key that seals data we can't rebuild** (a
   product whose threat model asks for it): before anything is sealed to
   it, it is archived as option B describes, namely
   - one one-use key per record, wrapped by a key that serves one product
     and one kind of record only;
   - an append-only ledger in the product's database of every record each
     key sealed, opened or shredded, and how long each must be kept;
   - the wrapping key sealed at mint to an archive key at a second vendor
     (Google Cloud KMS X-Wing today; OpenBao on our own nodes as the
     self-hosted seat), stored under compliance locks that are extended to
     the ledger's keep-until date and can't be shortened;
   - recovery and monthly drills by CI, with Jim approving each recovery.
   That work starts only with such a product, by its own decision with
   costs.

## Consequences

- Rule 15 in [secrets/AGENTS.md](../../AGENTS.md) and the
  [stance](../stance.md) get the exception (items 5 to 7).
- [Reliability decision 0004](../../../reliability/docs/decisions/0004-backups-in-r2-with-a-key-nobody-holds.md)
  is amended: no age key; the backups phase 0 to-do loses its key step.
- Blue Eel's consent forms to-do (done 2026-12-23,
  [forms.rs](../../../sparkhill/blue_eel_manage_worker/src/grants/forms.rs))
  becomes "keep forms unsealed in D1, with the wording version in their
  plain record", and removes the `sparkhill-data-key` declaration. Its Infra Mint run, waiting since
  [PR 1915](https://github.com/jimhillr/monorepo/pull/1915), can be
  rejected; if it already ran, the unused secret is deleted.
- To-dos in [secrets/issues/](../../issues/): [`sealing-keys-1`](../../issues/sealing-keys-1-mint-never-replaces.md) (Infra Mint
  guard) and [`sealing-keys-2`](../../issues/sealing-keys-2-sealed-hand-off.md) (sealed hand-off), plus the two product changes
  above in their own projects (Blue Eel's forms, and the backups
  manifest in backups phase 1).

## Cost at scale

Projects now: 39 (`ls */docs/cost.toml | wc -l`, 2026-12-22). This
removes two planned keys and adds no service. "Implemented everywhere"
means every product keeps its data under its store's encryption, and the
two keys left are guarded by Infra Mint.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 39 | $0 | None new | 4 PRs once (Infra Mint guard, hand-off, Blue Eel forms with their plain record, backups manifest) |
| 5x | 195 | $0 | None new | None per project |
| 100x | 3,900 | $0; option B, if a product needs it, about $0.15 a month in KMS plus storage | None new | About 6 PRs once, the first time a product needs option B |

Estimates are not spend and never go in the financial ledger.

## Downsides

- **A leaked token or Cloudflare itself could read the forms and
  backups.** That is already true of every other piece of user data we
  keep; option B is the answer when a product's threat model says it isn't
  acceptable.
- **The second backup seat must be at a vendor that encrypts at rest**
  and keeps the bucket private; that becomes part of its sign-off.
- **Grants stay sealed in git**, so their key still matters; losing it
  costs an hour of resealing, not data.

## Revisit

- When any product's threat model asks for data unreadable with our own
  tokens: option B, by its own decision.
- If Cloudflare ships a KMS with deletion protection: it may become
  option B's archive key.
- When our own nodes run (forge decision 0002): OpenBao is the
  self-hosted archive seat.
