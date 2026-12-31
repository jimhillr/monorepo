---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Blue Eel native apps / Phase 2: tablets"
order: 46
added: 2026-12-30
---

Use the built Android app on an emulator each week, so an update to Android's tools or to a shared library that breaks it is seen (E2E-007, [testing.md](../../standards/docs/testing.md)). Today `.github/workflows/pull-request-android-tablet.yml` does it only when a pull request changes the native app, or by hand. A schedule belongs on our own [job runner](../../operate/job_runner/README.md), not in a forge. For that the runner needs a Linux machine with KVM (its containers have none), about 8 GB of memory, 30 GB of disk for Google's SDK, the NDK, Java 17 and the emulator's Android 16 image, and the `android` hosts in `../../forge/ci/egress.toml`. A run is about half an hour. The iPad app needs the same (`.github/workflows/pull-request-ipad.yml` checks it today), on a Mac with Xcode, which our runner has none of. Work out what each would cost first, and ask Jim before adding a paid machine.
