---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

HOME-004 says a request with no quota headers counts as one used, but `ZillowClient::property_details` in `src/zillow.rs` only calls `record_quota` after `send()` returns a response. If the request reaches RapidAPI and the reply is lost (a timeout or reset while reading), `send()` fails with `?` and the saved quota stays one too high, so near the end of the period homer can send a request the free plan can't cover. Count the request as used (`after_unreported_request`) when `send()` fails after connecting (`reqwest::Error::is_timeout`, or any error that isn't `is_connect`), set an explicit client timeout, and test it with a mock that drops the connection. Found by the homer actor: [report](../docs/audits/2026-11-29-homer-requirements-reality.md).
