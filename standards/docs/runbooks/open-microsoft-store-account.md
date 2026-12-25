# Open the Microsoft Store developer account for Blue Eel

- **Kind:** one-time
- **Status:** open (issues/human/open-microsoft-store-account.md)
- **Time:** about 20 minutes
- **Cost:** $0 for an individual (check the company fee: $99 once, being dropped)
  ([Microsoft](https://blogs.windows.com/windowsdeveloper/2025/09/10/free-developer-registration-for-individual-developers-on-microsoft-store/))

## What it's for

Blue Eel's Windows app is released through the Microsoft Store, which signs
it free ([decision 0009](../../../sparkhill/docs/decisions/0009-native-apps.md)). Without
the store we would buy a certificate for $150 to $300 a year.

## Why a person

Microsoft checks a real person's identity and that person accepts its
agreement. Agents never accept terms.

## Before you start

- The tablet apps are out.
- The same choice of seller as for Apple and Google.
- A Microsoft account and a government ID.

## Steps

1. Open <https://storedeveloper.microsoft.com> and start registration.
2. Choose individual, or company if a company is the seller.
3. Confirm your identity and accept the agreement.
4. Tell the thread "done".

## Where secrets go

None yet. Any upload credential comes later, through
[secrets/AGENTS.md](../../../secrets/AGENTS.md).

## Verify

Partner Center opens and lets you reserve an app name.

## Undo or rotate

Close the account in Partner Center's account settings.
