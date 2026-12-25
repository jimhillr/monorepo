# Open the Apple Developer account for Blue Eel

- **Kind:** one-time
- **Status:** open (issues/human/open-apple-developer-account.md)
- **Time:** about 30 minutes, then a wait while Apple checks; a company also waits for its D-U-N-S number
- **Cost:** $99 a year, renewed every year ([Apple](https://developer.apple.com/programs/enroll/)). A nonprofit or an accredited school can ask Apple to waive it

## What it's for

Blue Eel's iPad and Mac apps can't reach a real device through TestFlight,
or a store, without it ([decision 0009](../../../sparkhill/docs/decisions/0009-native-apps.md)). Until
then agents test in a simulator, which needs no account.

## Why a person

Apple checks a real person's identity, and the agreement and the payment
are that person's. Agents never accept terms or pay.

## Before you start

- An agent has said the iPad app passed its exit test.
- Decide who the seller is. An individual's **legal name shows on the App
  Store**. An organization's name shows instead, but it must be a legal
  entity (no trade names) with a D-U-N-S number.
- An Apple Account in your legal name with two-factor authentication on. A
  street address: Apple takes no P.O. boxes.

## Steps

1. Open <https://developer.apple.com/programs/enroll/> and start
   enrollment.
2. Choose individual, or organization if a company is the seller.
3. Confirm your identity, accept the agreement and pay.
4. When Apple's welcome mail arrives, sign in at
   <https://appstoreconnect.apple.com> and accept anything it asks.
5. Tell the thread "done". Don't make any key or certificate: an agent
   brings those to you one at a time.

## Where secrets go

None yet. The API key and certificates come later, through
[secrets/AGENTS.md](../../../secrets/AGENTS.md).

## Verify

App Store Connect opens and shows **Apps** with no warning about the
membership. An agent then adds the yearly renewal to `cost/budgets/`.

## Undo or rotate

Turn off auto-renew in the Apple Developer account. When the membership
ends, the apps leave the store.
