# luggage requirements

What luggage must do for the people who use it, in the format of
[standards/docs/evals.md](../../standards/docs/evals.md). Written
2026-12-07 from Jim's ask quoted in the [product definition](product.md).
How we get there is in the
[technical plan](plans/2026-12-architecture.md). Status: **proposed**;
nothing here is built yet, and only phases 0 and 1 of the plan are
cleared to build (Jim, 2026-12-08).

The numbers group the requirements: 0xx no vendor holds you, 1xx storage
vendors see nothing, 2xx sharing, 3xx the person's own safety, 4xx owning digital things (the final stage,
added 2026-12-08). Ids are
in order of writing within a group, so LUGG-210 follows LUGG-209.

## LUGG-001: Move to another locker in one click

- Priority: must
- Why: Jim, 2026-12-07: "I want it to be one click to move your data from
  one vendor to another."
- Accept: from the app, picking a new locker and confirming copies every
  object, checks each arrived intact, and switches over, with nothing
  re-sealed and no key changed. It resumes after an interruption, and the
  old locker can then be emptied.

## LUGG-002: Keep two or more lockers in step

- Priority: must
- Why: Jim: "sync to two vendors". Losing one vendor, or one vendor's
  account, must lose nothing.
- Accept: with two lockers on, a change made on any device reaches both,
  and the closet opens in full from either one alone.

## LUGG-003: A homelab can be the main copy

- Priority: must
- Why: Jim: "or even sync to a homelab and only to vendors as a backup."
- Accept: a locker on the person's own hardware can be marked as the main
  one. Vendor lockers then receive copies only, and everything keeps
  working while every vendor is unreachable.

## LUGG-004: A closet can be read without us

- Priority: must
- Why: inverting dependence on one vendor has to include luggage itself.
- Accept: the format is published and versioned, and a stand-alone open
  tool opens a closet given only a copy of its objects and the recovery
  kit, with no luggage service running.

## LUGG-005: Data can come in from where it is today

- Priority: should
- Why: Jim: "Once on Google it's hard to get off Google." A closet is
  empty until existing data can enter it.
- Accept: at least one large vendor's standard export (an archive a person
  can request today) imports into cubes of public definitions, with a
  report of what was not understood.

## LUGG-101: A storage vendor can read nothing

- Priority: must
- Why: Jim: vendors "shouldn't be able to see my data".
- Accept: every byte a locker receives is sealed on the device first:
  content, tags, definitions in use, names and the list of other lockers.
  Object names are random. A conformance test stores known values and
  finds none of them in any stored object or name.

## LUGG-102: A storage vendor only stores

- Priority: must
- Why: Jim: vendors should not "interact with it at all, just store it."
- Accept: luggage uses only store, fetch, list and delete on a locker. It
  uses no vendor-held key, no vendor-side encryption setting it depends
  on, no vendor compute and no vendor query feature. Any store that
  offers those four calls can be a locker.

## LUGG-103: Every sealed item says what it is, to its owner

- Priority: must
- Why: Jim: "packages up data with some header data so we know what it
  is." Data that can't be identified can't be moved between apps or read
  years later.
- Accept: each cube has a tag naming its definition, version, id and
  times. The tag opens with a key that does not open the content. Every
  definition in use is public, and a copy is kept in the closet.

## LUGG-104: Changed, hidden or rolled-back objects are noticed

- Priority: must
- Why: a vendor that can't read can still corrupt, withhold or serve an
  old copy.
- Accept: a changed object fails to open. A missing object or an older
  state than a device has already seen is reported to the person, and
  with two lockers the good copy is used.

## LUGG-105: A vendor learns as little as possible from shape and timing

- Priority: should
- Why: sizes, counts and timing say something even when content is
  sealed.
- Accept: small items are packed together and sizes are padded to a few
  steps. The [threat model](threat.md) lists what a vendor can still
  observe, and the app shows that list.

## LUGG-106: Only the person holds the keys

- Priority: must
- Why: a key anyone else holds is a way in for them, for an attacker who
  breaks them, and for anyone who can compel them.
- Accept: keys are made on the person's device and never leave their
  devices unsealed. No luggage service, storage vendor or app maker can
  open a closet or reset access to it.

## LUGG-107: Sealing holds against a future quantum computer

- Priority: must
- Why: [security rule 6](../../standards/docs/security.md#rules); sealed
  objects sit with vendors for years, which is exactly what "harvest now,
  decrypt later" is aimed at.
- Accept: every public-key step is a hybrid of a post-quantum and a
  classical algorithm, symmetric keys are 256 bits, and the cryptography
  inventory lists no classical-only use for luggage.

## LUGG-108: A store sees more than sealed objects only by explicit choice

- Priority: must
- Why: Jim, 2026-12-07: "it might be okay to expose the keys of data,
  just not the data itself ... but we can't sacrifice privacy without
  being explicit about it."
- Accept: by default every store is at level 0 and LUGG-101 holds in
  full. A store sees keys, hashed or open, only when the cube definition
  permits that level, the person turned it on for that store, and the app
  lists what that store can then see. Fields marked personal or special
  never go above hashed keys. A conformance test finds nothing in a store
  above its level.

## LUGG-109: Queries are fast where the data is

- Priority: should
- Why: Jim, 2026-12-07: "SQL is pretty performant because it has access
  to all the data." On the person's device it does, at no privacy cost.
- Accept: an app can run SQL-style queries (filter, join, sort) over the
  cubes it was granted through a local index, and a query over 100,000
  cubes on a phone answers within 100 ms (p95). The figure is a first
  guess, to be set from phase 1's measurements.

## LUGG-201: A handover holds only the chosen fields

- Priority: must
- Why: Jim: "field level decryption where a user provides only what they
  are permitting for the saas".
- Accept: a bag contains the fields the person approved and nothing else
  from those cubes: no other values, no keys that open them, and no key
  that opens anything stored in a locker.

## LUGG-202: A handover ends

- Priority: must
- Why: Jim: "share our data for a limited time ... which expires."
- Accept: every grant has an end date. After it, a recipient that has not
  already opened a bag can't open it, no new bag is issued, and nothing
  written to the closet afterwards is readable by that recipient.

## LUGG-203: The person can end a handover early

- Priority: must
- Why: consent that can't be withdrawn isn't consent.
- Accept: ending a grant takes one action and has the same effect as its
  end date arriving, within a minute.

## LUGG-204: Terms travel with the data and are signed before it opens

- Priority: must
- Why: Jim: "the payload should include legal bindings that state that
  this is not allowed and any data retained MUST be deleted per the
  payloads requirements."
- Accept: every bag names its terms by a hash of their exact text and
  states the purpose, the end date and the deletion duty in a form both a
  person and a program can read. No bag can be opened until the recipient
  has signed those terms for that bag.

## LUGG-205: Both sides hold receipts

- Priority: must
- Why: a duty nobody can prove was accepted can't be enforced.
- Accept: the person holds a signed record of each grant, each acceptance
  of terms, each opening and each confirmation of deletion, kept in their
  closet. A recipient that doesn't confirm deletion when due is shown as
  overdue.

## LUGG-206: The app is plain about what is enforced

- Priority: must
- Why: [user trust](../../standards/docs/user-trust.md) rule 3. Jim: "I
  understand once it is decrypted that it can be copied".
- Accept: every consent screen separates what technology enforces from
  what the terms require, and nowhere says or implies a recipient is
  unable to keep a copy.

## LUGG-207: A person knows who is asking

- Priority: must
- Why: a convincing fake recipient is the easiest way to take data.
- Accept: a request shows the recipient's verified legal name and the
  web address its keys are published at, and a recipient that can't be
  verified is refused or clearly marked.

## LUGG-208: Leaks point back to who leaked

- Priority: should
- Why: the contractual part of the promise works only if a breach can be
  noticed and pinned on someone.
- Accept: where a field's type allows it (an email address, a phone
  alias), a recipient gets a value unique to that grant, and the app can
  say which grant a leaked value came from.

## LUGG-209: An answer instead of the data

- Priority: could
- Why: the only data a recipient can't keep is data it never got.
- Accept: a definition can offer derived answers ("is over 18", "lives in
  this country"), and a grant can hand over the answer without the field.

## LUGG-210: The person can revoke a grant and demand deletion now

- Priority: must
- Why: Jim, 2026-12-07: "a specific second request to delete data, so
  even if the timebox has not expired a user (knowing their grants, can
  revoke them proactively)".
- Accept: one screen lists every grant, live and ended. Revoking one, or
  all, stops key releases within a minute (LUGG-203) and sends the
  recipient a signed deletion demand, retried until acknowledged. The
  terms give the recipient a fixed time to delete and return a signed
  receipt, and a grant with no receipt by then shows as overdue. A demand
  can also be sent for a grant that has already ended.

## LUGG-301: An app on the device gets only its own cubes

- Priority: must
- Why: an app built on luggage is also a party the person is trusting.
- Accept: an app is given keys for the cube definitions the person
  approved for it and no others, and can't read the rest of the closet.

## LUGG-302: Deleting something makes every copy unreadable

- Priority: must
- Why: a vendor may keep objects after being asked to delete them.
- Accept: when a person deletes a cube, the key that opened it is
  destroyed on every device, so no copy held by any locker can be opened
  again, whatever the vendor kept.

## LUGG-303: Losing a device doesn't lose the closet, or open it

- Priority: must
- Why: with no reset by us, a lost phone must not be the end, and a found
  phone must not be a way in.
- Accept: a new device joins with another device or the recovery kit.
  Removing a device rotates the keys it knew. The app checks, at setup and
  now and then after, that the person still has a working recovery kit.

## LUGG-304: It works offline

- Priority: should
- Why: the data is the person's, so it should be on their device, not
  behind a connection.
- Accept: reading and changing cubes works with no network, and changes
  reach the lockers when one is next reachable.

## LUGG-305: The core costs a person nothing beyond their own storage

- Priority: should
- Why: [cost/AGENTS.md](../../cost/AGENTS.md); a paywall around a
  person's own data would be another kind of lock-in.
- Accept: sealing, syncing, moving and sharing work with lockers the
  person already has, with no payment to us.

## LUGG-401: A purchase is the person's for good

- Priority: could
- Why: Jim, 2026-12-08: "allow people to own digital things again. So
  when you buy a song it's yours forever." The final stage, after
  everything above.
- Accept: a seller's signed deed and the work it names are kept in the
  person's closet. Both still open and check, with no network, after the
  seller's service and the person's account with it are gone.

## LUGG-402: Any player can check a deed

- Priority: could
- Why: Jim: "You get choice of music player back instead of the music
  license and the music player being linked."
- Accept: two players written by unrelated parties from the public spec
  alone both verify the same deed and play the same work, with no
  agreement with the seller and no key from us.

## LUGG-403: A deed says in plain terms what the person may do

- Priority: could
- Why: ownership that depends on a store's changing terms is not
  ownership.
- Accept: every deed carries its rights in machine-readable and plain
  form: use on any device and player, no end date, and whether it may be
  given, lent, sold or inherited. The seller can't change or withdraw it
  after the refund window the deed states.

## LUGG-404: Deeds don't track the person

- Priority: could
- Why: user trust and privacy come first; a portable licence must not
  become a portable identifier.
- Accept: each seller sees a different holder key. A player learns only
  the deeds of the kinds the person approved for it. Playing a work
  contacts nobody.

## LUGG-405: A transferable deed changes hands once

- Priority: could
- Why: Jim asks for licences that are portable; giving or leaving a
  purchase to someone is part of owning it, where the seller's terms and
  the law allow.
- Accept: where a deed's terms allow transfer, the old holder signs it
  over, the transfer log shows one current holder, and a player refuses
  the old holder's copy once it has seen the newer entry.

## LUGG-406: Any copy of a work opens with any valid deed for it

- Priority: could
- Why: Jim, 2026-12-08: "Copying a file should be allowed, but that file
  should be able to play with SOME valid deed, not just the specific
  deed I own ... Person A can copy theirs to Person B and Person B's
  deed should still open it."
- Accept: for a work sealed to the work, two people who each hold a deed
  for the same release can swap files and each still plays it with their
  own deed. The player checks the file's hash against the deed. Someone
  with the file and no deed can't open it.

## LUGG-407: A holder alone can't release a work's key

- Priority: could
- Why: Jim, 2026-12-08: "the deed would be sealed from a deed holder, so
  a dishonest deed holder can't release it ... the player would need
  your key and the songs key".
- Accept: for a double-sealed work, nothing in the person's closet opens
  the work without a player that holds the players' key. Any maker gets
  that key by signing the player terms, with no seller's approval. Play
  works offline, and reports nothing about the person or what they play.
