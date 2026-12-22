# 0006. One vendor key per workload, named at the vendor after that workload's resource ID

- Status: Accepted (Jim, in a thread, 2026-12-22 22:13 UTC; his approval of the PR that adds this record confirms it)
- Date: 2026-12-22
- Deciders: Jim
- Asked by: Jim, 2026-12-22, after revoking Bear Down's old BALLDONTLIE key and making a new one for the live Worker's move to `api.bear-down`: "we should document that in our secrets inventory. The name of the balldontlie key is jhr-sv-p1-q190wfq5. In general, a secret key/token should be 1-to-1 with it's user, so we should try to always name our keys in the vendor as the workload on our platform using it. That should make it very easy to find."
- Number: project-local, after [0005](0005-own-keys-only-where-needed.md).
- Related: [0003](0003-declared-secrets-named-by-kind.md) (the name of the *slot* a key sits in: `_KEY`, `_TOKEN` and the rest), [0004](0004-mint-and-approve-in-pane.md) (the change log and inventory), [secrets/AGENTS.md](../../AGENTS.md) "A key lives only in its target secret", [standards/docs/name-mutability.md](../../../standards/docs/name-mutability.md) (resource IDs, NAM-202 and NAM-203), [secret-rotation.md](../../../standards/docs/secret-rotation.md) (the list of every long-lived secret).

## Context

Decision 0003 names the slot a value sits in (`BALLDONTLIE_API_KEY`), so
anyone reading a config knows it holds a secret. It says nothing about
what the key is called **at the vendor**. That name is what a person sees
on the vendor's dashboard when they revoke, roll or audit a key, and until
now it was whatever the person typed, or the vendor's default ("Default
key", "API key 1").

On 2026-12-22 Bear Down's live Worker moved to a new Worker,
`jhr-sv-p1-q190wfq5`. Jim deleted the old Worker's secret, revoked the old
BALLDONTLIE key and made a new key for the new Worker, naming it
`jhr-sv-p1-q190wfq5`. With that name, the vendor's dashboard and our repo
point at each other: the key's name is the workload's resource ID, and its
[resource record](../../../bear_down/docs/resources/jhr-sv-p1-q190wfq5.toml)
says what the workload is.

A key shared by two workloads is harder to rotate (both must change in one
sitting), wider in what a leak opens, and impossible to revoke for one of
them alone.

## Decision

1. **One key per workload.** Every vendor key or token we make is used by
   exactly one workload (a Worker, a Container app, a CI job, a scheduled
   run): never shared between two, and a workload holds one key per
   vendor permission set it needs. Moving or replacing a workload means a
   new key for the new one and the old key revoked, as on 2026-12-22.
2. **Named at the vendor after the workload.** The key's name or label at
   the vendor is the workload's resource ID (`jhr-<type>-<lifecycle>-<id>`,
   NAM-202). A workload with no resource ID yet uses its current name (for
   example `jimhillr-deploy-cookbook`) and its keys are renamed when it gets
   one. Where a vendor lets us add a note or description, it names the
   secret slot too (for example `BALLDONTLIE_API_KEY`). Where a vendor
   doesn't let us name keys, the inventory row says so.
3. **The inventory records the vendor name.** Each row in
   [secret-rotation.md](../../../standards/docs/secret-rotation.md) (and
   later decision 0004's inventory, and `vendor_name` in each
   `docs/secrets.toml`) gives the key's vendor-side name and the workload
   it belongs to, so finding a key on a dashboard, or the workload behind
   a key, is one lookup. When a key is remade, its row gets the date and
   says what it replaced.
4. **Minted credentials follow the same rule.** Infra Mint sets
   `vendor_name` from the declaration; a declaration whose credential
   serves several workloads is split, one per workload, as it next
   rotates. The steps are [a to-do](../../issues/key-per-workload.md).

## Consequences

- Revoking one workload's access is one click at the vendor, and a key
  seen in a vendor's log or a leak report names the workload that used it.
- Runbooks that have a person make a key say what to name it.
- Existing keys keep their names until they next rotate; the to-do lists
  them and renames or splits each at that rotation, not before.
- Some shared credentials today (the repository-wide Cloudflare read
  token, for example) become several narrower ones. That is more tokens to
  mint, but each is smaller, and Infra Mint makes them without a person.

## Cost at scale

$0 a month now, at 5x and at 100x: vendors don't charge per key on the
plans we use. Splitting shared tokens adds a few calls to each Infra Mint
run, far inside Cloudflare's API limit (1,200 per 5 minutes). Claude Code
effort is the one to-do thread.

## Downsides

- More keys to track. The inventory and the 0003 declarations carry that,
  and each key is narrower.
- A resource ID isn't readable on its own: the dashboard shows
  `jhr-sv-p1-q190wfq5`, not "Bear Down live". The resource record answers
  that, and a vendor note field, where there is one, can carry the slot
  name.
- A vendor that caps the number of keys on a free plan could block a
  split; the to-do checks each vendor's limit first.
