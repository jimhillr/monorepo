---
id: HUM-3NTP
project: sparkhill
added: 2026-12-24
blocked: "waiting on decision 0009 and the Android exit test (sparkhill native-2-android-tablet)"
unblocks: sparkhill native-2-release-lane
runbook: standards/docs/runbooks/open-google-play-account.md
---

## Requirement

Open a Google Play Console account ($25 once) so Blue Eel can be tested and released on Android tablets, and find at least 12 people with Android devices to test it for 14 days in a row if it is a personal account. Do this only once an agent says the Android app passed its exit test.

## Why it can't be automated

Google checks a real person's identity and takes a payment; no API creates an account, and agents never accept terms or pay.

## Runbook

[Open the Google Play developer account for Blue Eel](../../standards/docs/runbooks/open-google-play-account.md)
