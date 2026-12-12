# The Power of 10: Rules for Developing Safety-Critical Code

- **Owner:** Gerard J. Holzmann, NASA/JPL Laboratory for Reliable Software.
- **Original:** "The Power of 10: Rules for Developing Safety-Critical
  Code", IEEE Computer 39(6), June 2006
  (<https://doi.org/10.1109/MC.2006.212>); overview on
  [Wikipedia](https://en.wikipedia.org/wiki/The_Power_of_10:_Rules_for_Developing_Safety-Critical_Code).
- **License:** copyright IEEE and the author. Summary only here.
- **Added:** 2026-12-12, from Jim's ask of 2026-12-10 (decision 0042).

## What we take

- **Control flow simple enough to analyze** (rules 1 and 2): no recursion
  without a stated bound, and every loop with a bound you can point to.
  These matter most in our parsers of outside text.
- **Short functions** (rule 4): Holzmann's 60 lines is already QUAL-202.
- **Invariants checked, not assumed** (rule 5), with assertions free of
  side effects. In Rust, types carry most invariants first.
- **Smallest scope, checked returns, validated parameters** (rules 6 and
  7), which Rust mostly enforces and clippy finishes.
- **Few macros** (rule 8), read as Rust's macros and `cfg`.
- **Every warning on, every day** (rule 10).
- **Few rules, each one checkable by a tool**: the reason the list stops
  at ten, and the reason we pair each rule with an enforcer.

## What we leave

- **No heap after initialization** (rule 3): it would rule out Workers,
  CLIs and web apps. We keep its intent: growth from outside input is
  capped and memory is never leaked.
- **No function pointers** (half of rule 9): about C call graphs; closures
  and trait objects are core Rust. Raw pointers are already forbidden with
  `unsafe`.
- **Two assertions per function as a count**: it rewards trivial ones.

## Where it shows up

[standards/docs/power-of-ten.md](../../../standards/docs/power-of-ten.md)
(the P10 rules and how to record an exception) and
[decision 0042](../../../standards/docs/decisions/0042-power-of-ten.md).
