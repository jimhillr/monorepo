# 0011. An app opens signed in once the person has signed in there

- Status: Accepted (Jim chose "One press the first time in each app" on a
  decision card in the project thread, 2027-01-02)
- Decided by: Jim
- Date: 2027-01-02
- Builds on: [decision 0027](../../../standards/docs/decisions/0027-one-jimhillr-account.md)
  (one jimhillr account), [decision 0051](../../../standards/docs/decisions/0051-no-automatic-sign-in-redirect.md)
  (no automatic redirect to sign-in) and SUB-005 in
  [subdomains.md](../../../standards/docs/subdomains.md) (no cookie or
  sign-in scoped to `.jimhillr.com`)

## Context

Jim, 2027-01-02: "I want my signin on blue-eel.jimhillr.com to remain
logged in when I navigate to Cahokia.jimhillr.com". He isn't asking for
sign-ins that last longer.

Every app already uses one sign-in page, `account.jimhillr.com`, which
remembers who signed in on a browser. But tokens live in an app's memory
only, and no app asked that page anything as it opened, so each one started
signed out and needed a press of **Sign in**, though no password.

## Options

| Option | Signed in on the very first visit to an app | Who else is touched | Money |
| --- | --- | --- | --- |
| A. Each app remembers that somebody signed in to it on this browser, and only then asks | No: one press per app and browser | Nobody | $0 |
| B. A yes/no cookie on `.jimhillr.com` that every app reads | Yes | Every jimhillr host is sent it, Blue Eel's children's pages too. Changes SUB-005 and Blue Eel's SPRK-006 ("sets no cookie") | $0 |
| C. Every app asks on every visit | Yes | Every visitor's browser contacts Auth0, though most never sign in. Undoes the on-demand sign-in of Cookbook and Cahokia | $0 |
| D. Redirect to the sign-in page and back on load | Yes | Every visitor, and decision 0051 forbids it | $0 |

## Decision

Option A.

1. After a sign-in finishes, `auth_sdk` keeps `auth_signed_in_here` = `1`
   in the app's own `localStorage`. It says that somebody signed in here,
   never who. **Sign out** in that app removes it.
2. When it is there as the app starts, the app calls
   `web::silent::resume`: a hidden frame asks the sign-in page who is
   signed in (`prompt=none`, `response_mode=web_message`). That page never
   shows a form there; it answers with a code or `login_required`. The
   answer goes through the same checks as any sign-in (PKCE, `state`,
   nonce, signature), and only a message from that frame and that origin
   counts.
3. The button works meanwhile and a press of it wins. When nobody is
   signed in, or anything fails, the app stays signed out and shows no
   error, since nobody asked for anything.
4. No refresh token is asked for, and tokens stay in memory.
5. An app reads the note once, as it starts. Whatever may never run beside
   a token (Cookbook's session replay, standards decision 0044 item 4)
   stays off for that whole page load.
6. An app's policy allows `account.jimhillr.com` in `frame-src`, and no
   other frame.
7. **Blue Eel never does this.** It asks for the password or passkey at
   every sign-in, because a tablet may be in a child's hands (sparkhill
   decision 0006 item 4). Signing in there does sign the person in to the
   other apps.

Cahokia and Cookbook do it now. Bear Down's admin page and Cued have a
to-do each.

## Downsides

- The first visit to each app on each browser takes one press, and so does
  the first one after signing out there.
- On a shared device, whoever opens the app is signed in as the person who
  hasn't signed out. Before, that took one press and no password, so it is
  no new way in, but it is easier to do by accident. An app that shows
  something private asks for a recent sign-in first
  (`WebAuthProvider::sign_in_again`).
- Signing out in one app ends the shared sign-in, but another app's open
  tab stays signed in until it is reloaded, as before.
- It works only while the apps and the sign-in page share a domain:
  browsers keep a frame's sign-in from a page on another one. An app that
  moves to its own domain goes back to one press.

## Cost at scale

| Scale | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (2 apps) | $0 | Auth0's sign-in service answers 300 requests a minute on our tenant (its `x-ratelimit-limit`, read 2027-01-02); each page load of someone who signed in makes a handful | This change |
| 5x | $0 | Same; a person is counted once in the 25,000 monthly active users however often apps ask | A few lines per app |
| 100x | $0 until 25,000 monthly active users | The requests a minute, at a busy hour; asking once per visit instead of once per page load comes first | Same |
