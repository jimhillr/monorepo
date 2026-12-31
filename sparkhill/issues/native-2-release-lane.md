---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 70
added: 2026-12-24
---

Build the lane that signs and uploads a native release ([decision 0009](../docs/decisions/0009-native-apps.md) items 10 and 11). One job builds from a commit on `main` with no secrets; a second, which runs no project code, signs and uploads to TestFlight or a Google Play closed test; Jim approves each. Mint an App Store Connect API key, Apple certificates and the Google Play upload key and service account under `../../secrets/AGENTS.md`, one per workload, and list them in `../../standards/settings.toml`. Add the budget files and billing checks for Apple and Google (`../../cost/AGENTS.md`), their radar entries, and the runners' new hosts in `../../forge/ci/egress.toml`. `mise run release:android` makes the unsigned `.aab` for 64-bit ARM tablets; `dx` 0.7.10 gives every build version code 1, and Google Play refuses the same one twice, so set it here. `mise run release:ipad` makes the unsigned iPad `.app`; before it is signed, add the `DT*` build keys Xcode writes to its `Info.plist`, raise `CFBundleVersion` for each upload, and take the transparency channel out of the 1024-pixel icon, which the App Store refuses. Offer Android's on large screens only at release; the closed test also takes phones, so 12 testers can be found. Add a test that the API Worker still answers the oldest released app version (item 11). Write it as a shared task so AV4's Windows release can use it. Waits on the human tasks HUM-EB0X and HUM-3NTP.
