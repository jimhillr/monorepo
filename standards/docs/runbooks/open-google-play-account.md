# Open the Google Play developer account for Blue Eel

- **Kind:** one-time
- **Status:** open (issues/human/open-google-play-account.md)
- **Time:** about 30 minutes, then a wait while Google checks; the closed test then runs for 14 days
- **Cost:** $25 once

## What it's for

Blue Eel can't be tested or released through Google Play without it
([decision 0009](../../../sparkhill/docs/decisions/0009-native-apps.md)). It also covers
[Android developer verification](https://developer.android.com/developer-verification),
which reaches every Android app worldwide in 2027.

## Why a person

Google checks a real person's identity, and the agreement and the payment
are that person's. Agents never accept terms or pay.

## Before you start

- An agent has said the Android app passed its exit test.
- The same choice of seller as for Apple. An organization needs a D-U-N-S
  number, which can take up to 28 days.
- A Google Account to own it, with two-step verification on, and a
  government ID.
- For a personal account: 12 people who will join a test and stay in it
  for 14 days in a row. Ask a few more, in case some leave.

## Steps

1. Open <https://play.google.com/console/signup>.
2. Choose personal, or organization if a company is the seller. Read what
   Google says it will show publicly before you accept.
3. Confirm your identity and pay.
4. Tell the thread "done". An agent prepares the closed test and gives you
   the link to send to the testers.
5. After 14 days, the Play Console's dashboard offers to apply for
   production access. Tell the thread, and an agent drafts the answers.

## Where secrets go

None yet. The upload key and the service account come later, through
[secrets/AGENTS.md](../../../secrets/AGENTS.md).

## Verify

The Play Console opens and lets you create an app.

## Undo or rotate

Close the account from the Play Console's settings. Google decides on any
refund.
