# User trust comes first

Jim, 2026-12-05: "We should [put] somewhere in our standards that user trust,
privacy and safety are top priorities over all else."

This is the first standard. When it conflicts with any other rule, plan,
budget or deadline in this repo, it wins.

## The rule

The trust, privacy and safety of the people who use what we build outrank
everything else: speed, cost, features, growth, revenue, convenience and our
own tooling. When a choice trades one of these against the user, the user
wins, and the cheaper, faster or more featureful option waits until it can be
done without that trade.

In practice:

1. **Don't ship what would break a user's trust.** A change that would
   expose personal data, track people without consent, surprise them with
   what we collect or do, or put their account or safety at hazard does not
   land, however small, urgent or cheap it is. Fix it or leave it out.
2. **Collect the least, and only with consent.** Take only the data a
   feature needs, keep it no longer than it needs, and ask before anything
   optional (analytics, replays, experiments). The privacy and consent
   design is in
   [PR #1169](https://github.com/jimhillr/monorepo/pull/1169) (design_system
   privacy and consent decision 0001, under review).
3. **Be honest with users.** Say plainly what we collect, why, and who sees
   it, and never use patterns that trick people into choices.
4. **A user-trust concern stops the line.** An agent that sees a change
   (its own or anyone's) that puts users' trust, privacy or safety at hazard
   says so, marks the PR `must-requirement-changed` or labels it
   `needs-human`, and doesn't hand it on as ready. Cost, credit or schedule
   pressure is never a reason to proceed.
5. **When in doubt, ask Jim.** If a tradeoff touches users and the answer
   isn't clear, it's a decision for a person, not an agent.

## How it fits

- The **risk** domain is the one that protects end users (their privacy,
  data, accounts, security, CVEs, bug bounty): see **Risk** in the
  [glossary](glossary.md#risk) and the [risk domain](../../risk/README.md).
  This rule sets its priority above every other domain.
- The concrete rules that put it into effect are in
  [security.md](security.md) (no non-public data on a public surface, sign-in,
  headers, post-quantum cryptography) and each project's threat model.
- Cost rules such as "every service stays on its free plan"
  ([cost/AGENTS.md](../../cost/AGENTS.md)) never justify a weaker protection
  for users. If keeping users safe needs spending, raise it to Jim as a cost
  decision rather than cutting the protection.
