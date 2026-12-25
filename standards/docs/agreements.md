# Agreements: one live version, and everyone on it

What a person agrees to in a product (a notice, terms, an agreement, a
consent form) has one live version. The product's own database keeps which
version each person agreed to, and a person on an older one is asked again
before the product keeps or shares anything new for them. The design is
[decision 0057](decisions/0057-everyone-on-the-newest-agreement.md); the
rules sit under [user trust comes first](user-trust.md) and beside the
[privacy promises](privacy-promises.md).

Jim, 2026-12-24: "we should track what version of any documentation a user
agrees to and store that in product databases, so we always have a path to
upgrade them to the newest disclosures. We don't want to support a long
history of differing disclosures."

## Words

- **Agreement**: any document a person agrees to in a product, whatever
  its title.
- **Newest version**: the version in the committed file. No other version
  is live.
- **Something new**: anything the product would keep, share or do for the
  person that it doesn't already.

## Rules

| ID | Rule | Enforcer | State |
| --- | --- | --- | --- |
| AGR-101 | Each agreement is one committed file with a `version` and, in `changed`, one plain sentence on what that version changed. The page that shows it and the server that checks it read that file. A form people sign on paper prints its version instead. | Review | Blue Eel: met |
| AGR-102 | Only the newest version is in the code, the database's rules and the pages. Older words are in git's history, and no code asks which older version someone has. | Review | Blue Eel: met |
| AGR-103 | A change to what a person agrees to raises `version` and rewrites `changed`, in the same PR. A spelling fix does neither. A test holds a fingerprint of each version's words, so a change is never by accident. | Unit test in the product | Blue Eel: met (`src/agreements/tests.rs`) |
| AGR-104 | The product's own database keeps, by user ID, the version each person agreed to and when. An acceptance with no version counts as an older one. | Review; the product's tests | Blue Eel: met |
| AGR-105 | A person on an older version is shown, at their next visit, what changed, the whole document and one button to agree. Nothing already answered (such as a birth year) is asked again. | The product's tests | Blue Eel: met |
| AGR-106 | Until they agree, the server refuses anything new for them. Hiding a button isn't enough. | The product's tests | Blue Eel: met |
| AGR-107 | An older version never stands between a person and their rights: seeing, exporting, correcting, pausing, stopping a share and deleting always work. | The product's tests | Blue Eel: met |
| AGR-108 | What was agreed for a set time (a share, a signed form) runs to its end under the version it was agreed under, at most a year, and renews only under the newest. | The product's tests | Blue Eel: met |
| AGR-109 | A promise is never split by date ("before this day the old promise holds"). A change that keeps less, or keeps it for less time, applies to everyone at once. A change that keeps more applies to a person once they agree, or, where nobody agrees (a visitor's feedback), only to what is sent after the page says so. | Review | For new changes |

## How to change an agreement

1. Edit the document. Raise `version` and rewrite `changed` for someone who
   agreed to the version before.
2. Run the product's tests. The fingerprint test fails and says what to
   update.
3. Say in the PR who will be asked again, and take a screenshot of the
   page they will see.
4. Nothing else: the server compares versions, so everyone on an older one
   is asked at their next visit.

## How to add one to a product

1. Commit the file in the product's `docs/privacy/`, with `version = 1`.
2. Add a column for the version beside when it was agreed, keyed by user
   ID, in the product's own database.
3. Compare it with the committed version on the server, in the one place
   that answers "may this person do something new", and answer 409 when it
   is older.
4. Add the fingerprint test and the rights test (AGR-107).

Blue Eel's Worker is the example:
[`src/agreements.rs`](../../sparkhill/blue_eel_manage_worker/src/agreements.rs).
