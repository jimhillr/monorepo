- Actor: anonymous_visitor
- Audit: anonymous-visit
- Target: sparkhill

# Blue Eel as a newcomer sees it (2026-12-24)

Charter: "Make every app good for someone who has never signed in: they
land on our own page, learn what it is, can do what is free to do, and
choose when to sign in." Rules read:
[security.md](../../../standards/docs/security.md) rule 11,
[user-trust.md](../../../standards/docs/user-trust.md),
[web.md](../../../standards/docs/web.md) and
[decision 0008](../decisions/0008-journeys-by-actor.md).

## Since last look

First visit by this actor. Security rule 11 holds on all 37 addresses
tried: each answers on our own host with its own title, says what the page
is for before asking anyone to sign in, and sends nobody to a sign-in form
without a press. No page showed anything from behind sign-in.

## Scope

- Blue Eel live at `19e7af5` (deployed 2026-12-24 11:54 UTC). The Spark
  Hill website was not visited.
- Fresh browser profiles, a Pixel 5 first, then the home page at 1280 px.
- Every route in [main.rs](../../blue_eel/src/main.rs), an unknown address,
  the menu, the Guest button, the first letter from the home page to a
  wrong tracing, leaving and coming back, and Create a free account as far
  as Auth0's empty sign-up form.
- No account was made and no form was sent. Screenshots are in the audit
  inbox folder.
- Skipped as already being fixed: what a failed sign-in says, in
  [PR 2128](https://github.com/jimhillr/monorepo/pull/2128).

## Findings

In the order a newcomer would hit them.

1. **The home page doesn't say who it is for.** Children are never
   mentioned. Fixed on 2026-12-29: the sentence under the title says it is
   for children learning to write, including those with dyslexia.
2. **The first letter shown isn't ours:** an italic Georgia b, not the
   shape the app teaches.
   [blue-eel-landing-letter-is-ours](../../issues/blue-eel-landing-letter-is-ours.md)
3. **Try a letter opens a second welcome,** with an empty page and another
   Start button, where decision 0008 promises one tap.
   [blue-eel-one-tap-to-the-first-letter](../../issues/blue-eel-one-tap-to-the-first-letter.md)
4. **The first try never says what to do.** A learner who traces and waits
   gets no answer, because the unlabeled check mark must be pressed first.
   This is the one most likely to lose a new family.
   Fixed the same day by [pull request 2155](https://github.com/jimhillr/monorepo/pull/2155).
5. **Create a free account ends at a log-in form.**
   [blue-eel-create-account-opens-sign-up](../../issues/blue-eel-create-account-opens-sign-up.md)
6. **Practice settings offers to "Forget Standard",** a name nobody typed.
   [blue-eel-settings-without-a-name](../../issues/blue-eel-settings-without-a-name.md)
7. **Admin and expert pages invite strangers to make an account** that
   won't open them.
   [blue-eel-admin-pages-dont-invite-strangers](../../issues/blue-eel-admin-pages-dont-invite-strangers.md)

## Smaller notes

- Help opens as "Sparkhill user guide", about two products, and tells a
  phone visitor to use "the left bar", which on a phone is behind the menu
  button.
- Privacy starts with a clear summary, then runs to 10,964 px on a phone,
  most of it about accounts and schools a guest doesn't have.
- The person practicing has four names: Guest, Student, learner and
  Standard.
- After opening a letter without tracing it, the home page says "Carry on
  with letters".
- /congratulations, opened from a link, tells someone who has done nothing
  that they have graduated.

What works well: "Free. No account needed. Nothing leaves this device."
sits right under the main button, the five pages checked call no other
host, every signed-out page explains itself, and the page-not-found
page leads back home.

## Already tracked

- "Try again!" doesn't say what was wrong:
  [tracing-feedback-says-what-to-fix](../../issues/tracing-feedback-says-what-to-fix.md).
- The sign-in form says jimhillr, not Blue Eel:
  [sign-in-names-the-product](../../../auth_sdk/issues/sign-in-names-the-product.md).

## Not checked

- The sign-in form's look: its styles come from a host blocked in the
  audit sandbox.
- A right tracing, and the word and capital levels past their first card.
- A real finger on a real phone or tablet, Safari, and accessibility (axe).
- Speed, which the performance actor is auditing today.
