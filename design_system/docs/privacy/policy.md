# Standard privacy and data use policy

The one privacy policy every jimhillr app shows, from
[design_system decision 0001](../decisions/0001-privacy-and-consent.md).
Each app serves it at `/privacy` on its own origin. The shared text below
is the same everywhere; the parts in `{braces}` are filled at build time
from the app's own `docs/privacy.toml` and `docs/project.toml`, so an app
never writes its own policy and never keeps a privacy paragraph of its
own. A change to this text is a change to every app's policy, so it goes
through a PR Jim approves.

This is a draft for Jim's review, not legal advice. The operator
("jimhillr") and the contact (privacy@jimhillr.com) are Jim's answer to
open question 3 in the decision.

---

## Privacy at {app name}

{app name} is run by jimhillr. We built it to collect as little as
possible: no advertising, no selling or sharing of your data, no tracking
across other sites, and no account unless a feature needs one.

Last changed {date of the last change to this text or the app's
privacy.toml}.

### What we keep in your browser

These stay on your device. We list all of them, including the ones the
law doesn't make us ask about.

{one row per stored entry in privacy.toml: what it is, why, how long,
and "asks first" for entries that need your consent}

### What your browser sends us

{one row per sent entry in privacy.toml: what is sent, to whom, why, how
long it is kept, and whether it is published only as counts}

If a row says "asks first", nothing is stored or sent for it until you
say yes, and you can change your answer at any time under **Privacy
choices** at the bottom of every page.

### What we never do

- Sell your data, or share it for advertising.
- Track you on other sites, or let anyone else do it through ours.
- Use cookies or anything else to follow you, unless a row above says so
  and you said yes.
- Make decisions about you by automated means that affect you legally or
  in a similarly significant way.

### Privacy signals

If your browser sends Global Privacy Control or Do Not Track, we treat
it as "no" to everything that asks first, and we don't show you the
question.

### Who helps us run it

We use a few services to host and run {app name}. They process data only
on our instructions:

{one row per vendor named in privacy.toml: Cloudflare (hosting, the
telemetry service and cookieless page counts), Auth0 (sign-in, only if
you choose to sign in), PostHog (session replay, only if you say yes),
and where each one keeps data}

Some of them are in the United States. Where your data leaves the EU or
UK, the transfer relies on the EU-US Data Privacy Framework or the
vendor's standard contractual clauses.

### Why we may use your data

- **Running what you asked for** (contract or legitimate interest): the
  features you use, signing in, keeping the site secure and working.
- **Your consent**: everything marked "asks first".
- **Improving the site** (legitimate interest): counts of page views and
  errors with no identifier, which you can turn off under **Privacy
  choices** or with a privacy signal.

### Your rights

Wherever you live, you can ask us to tell you what we hold about you,
correct it, delete it, or stop using it, and you can take back any
consent you gave. You won't be treated differently for asking. In the EU
and UK you can also complain to your data protection authority. Write to
privacy@jimhillr.com; we answer within 30 days.

Most of what {app name} keeps is in your own browser. You can delete it
yourself by clearing this site's data in your browser's settings.

### Children

{app name} is not meant for children under 13 (16 in the EU) unless it
says so; {children's note from privacy.toml for an app made for
learners, such as Blue Eel}.

### Changes

When this policy or the list above changes, the date at the top changes.
If a change asks for something new, we ask you again before it starts.
