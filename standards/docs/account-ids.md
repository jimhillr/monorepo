# People in databases: account IDs, never emails

Jim, 2026-12-24: "I think it is pretty important that we don't use emails
as keys or references anywhere in our databases. A user requesting access
should be a reference to user_id."

A person in a database is their account ID. An email address can change,
and can pass to someone else, so a row that finds a person by one can
find the wrong person. Why, and how each case works, is in
[decision 0056](decisions/0056-account-ids-not-emails.md).

## Words

- **Account ID**: the permanent ID of a jimhillr account (`sub` in a
  token). It never changes when the email does.
- **Request**: one person asking another for something, such as access.
- **Invitation**: one person asking someone in, who may have no account
  yet.
- **Closed**: approved, accepted, declined, withdrawn or out of time.
- **Label**: what the person who gave access calls someone, such as "Ana,
  school OT". Never an email.

## Rules

| ID | Rule | Enforcer | State |
| --- | --- | --- | --- |
| PID-101 | A table refers to a person by account ID only. No email, phone number or name is a key, an index, a join or a filter. | Review; `chores email-columns`; `product_db` | `product_db`: built ([requests](../../product_db/docs/user/README.md#requests-and-invitations)). The check: built, by column name. It sees keys and indexes; joins and filters are left to review |
| PID-102 | An email is stored only on an open request or invitation, on its own row. | Same | Same. Columns that break it today are in [decision 0056](decisions/0056-account-ids-not-emails.md#what-breaks-the-rule-today) |
| PID-103 | When a request or invitation closes, the same write erases its email and name. What remains names people by account ID. Every one has an end date, 30 days at most. | `product_db` and its tests | `product_db`: built. Blue Eel's requests: tested for each way one closes |
| PID-104 | When an account's email changes, its open requests are deleted. | `product_db`; tests | `product_db`: built (`requests::cancel`). Open: [account 0001](../../account/docs/decisions/0001-change-your-account-email.md) |
| PID-105 | A form that asks for something says who will see the person's name and email. The page that shows them says when they were given. | Review; tests | Built: the roles library (AUTH-011) and [Blue Eel's own forms](../../sparkhill/blue_eel_manage_worker/README.md#names-labels-and-emails) |
| PID-106 | Mail to an account holder looks the address up as it is sent, and doesn't keep it. | Review; tests | Blue Eel [looks it up](../../sparkhill/blue_eel_manage_worker/README.md#names-labels-and-emails) for each notice, and keeps no new copy. Old ones go with [the column](../../sparkhill/issues/blue-eel-emails-3-remove.md) |
| PID-107 | A list of people who have access shows a label. It never keeps an email for show. | Review; tests | The roles library does (AUTH-011). Blue Eel shows labels, and keeps no new copy of the email. Old ones go with [the column](../../sparkhill/issues/blue-eel-emails-3-remove.md) |
| PID-108 | An invitation to an email is accepted only by an account whose confirmed email matches. It then holds the account ID, and the email is erased. | Review; tests | Open |

## Exceptions

An address may stay in a table when there is no account to refer to, as
with mail people send us. It is content, never a reference, and is erased
with the message. Each exception is listed with its reason in
[`standards/email-columns.toml`](../email-columns.toml), which `chores
email-columns` reads in the audit. The list only shrinks: an entry whose
column is gone, or whose to-do is closed, fails.

The check goes by column names, in each database as all its migrations leave
it. It can't see an email inside a JSON or note column, so a review still
looks for one.
