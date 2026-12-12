# auth_sdk requirements

What auth_sdk promises the people who use what it ships. These cover the
People and access page (`access_ui/`) that every management app mounts
([decision 0002](decisions/0002-one-admin-appoints-access-levels.md));
the sign-in flows still need theirs
([issue](../issues/write-requirements.md)). Format:
[standards/docs/evals.md](../../standards/docs/evals.md).

## AUTH-001: An app's admin can see and change who has access, in plain words

- Priority: must
- Why: Jim appoints domain experts and curators himself, from the app,
  without a PR or knowing anyone's account ID (decision 0002).
- Accept: the page lists who is asking (by email and day), who has which
  level, what each level can do, and every change in plain sentences;
  approve, decline, change level and remove each take one or two clicks;
  no account ID or relation name is ever shown.

## AUTH-002: Only the admin can see or change who has access

- Priority: must
- Why: who may use a management app protects the product's users; a
  mistake or an outage must never let someone in.
- Accept: anyone without the app's `appoint` permission gets "no" and
  learns nobody's email; nobody can be made admin or remove the admin
  from the page; approving needs a request from that person and uses
  the email they signed in with, not one typed into the page; a
  database outage changes nothing and says so.

## AUTH-003: The access pages never send anyone off the app

- Priority: should
- Why: applications never link to GitHub or any forge (AGENTS.md, Jim
  2026-12-05).
- Accept: the People and access and "no access" pages have no link to a
  forge or another site.

## AUTH-004: Someone without access learns their request reached the admin

- Priority: should
- Why: a person who signs in and sees nothing needs to know what happens
  next, without asking anyone for an account ID.
- Accept: the "no access" page says the admin will see the request with
  the email they signed in with, to reload once approved, and that an
  unanswered request is deleted after 30 days.
