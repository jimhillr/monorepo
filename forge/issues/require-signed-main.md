---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-25
---

Refuse unverified commits on main (Jim, 2026-12-25: "Now that we have signed commits does it make sense to prevent unverified commits?"). Main only, never branches. Start a few days after `SIGN_COMMITS` went to `"1"`, once the landings since then show Verified on both forges.

1. **GitHub:** require signed commits in main's ruleset (`required_signatures`), in the `github` stack in `infra`. The gate is on every main ruleset's bypass list (`src/stacks/github.rs`), and a bypass skips the rule, so this one needs its own ruleset without the gate on the list. First check on a throwaway branch's ruleset that it takes a commit the gate makes through the API.
2. **The gate:** today a landing with no usable key goes out unsigned, so a lost key can't stop every merge (`forge/merger/src/signing_glue.rs`). With the rule on, GitHub would refuse that landing, so make the gate stop before either main moves and say why, or main could split.
3. **Break-glass:** write the runbook first. It covers a lost key, and Jim's GitHub account losing the key or the address, and says how Jim lifts the rule, lands the fix and puts the rule back.
4. **GitLab:** check whether its push rule that rejects unsigned commits is on our plan (believed to be paid). If not, the gate's own check in step 2 covers GitLab, because only the gate writes main.
