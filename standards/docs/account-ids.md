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
| PID-101 | A table refers to a person by account ID only. No email, phone number or name is a key, an index, a join or a filter. | Review; `chores email-columns`; `product_db` | `product_db`: built ([requests](../../product_db/docs/user/README.md#requests-and-invitations)). Open: [the check](../../chores/issues/email-columns-check.md) |
| PID-102 | An email is stored only on an open request or invitation, on its own row. | Same | Same. Columns that break it today are in [decision 0056](decisions/0056-account-ids-not-emails.md#what-breaks-the-rule-today) |
| PID-103 | When a request or invitation closes, the same write erases its email and name. What remains names people by account ID. Every one has an end date, 30 days at most. | `product_db` and its tests | `product_db`: built. Products: open, as each moves its requests to it |
| PID-104 | When an account's email changes, its open requests are deleted. | `product_db`; tests | `product_db`: built (`requests::cancel`). Open: [account 0001](../../account/docs/decisions/0001-change-your-account-email.md) |
| PID-105 | A form that asks for something says who will see the person's name and email. The page that shows them says when they were given. | Review; tests | The roles library does (AUTH-011); Blue Eel's own forms are open |
| PID-106 | Mail to an account holder looks the address up as it is sent, and doesn't keep it. | Review; tests | [The lookup](../../auth_sdk/account/README.md#looking-up-an-email) is there; Blue Eel is open: [its steps](../../sparkhill/issues/blue-eel-emails-1-add.md) |
| PID-107 | A list of people who have access shows a label. It never keeps an email for show. | Review; tests | The roles library does (AUTH-011); Blue Eel is open: [its steps](../../sparkhill/issues/blue-eel-emails-1-add.md) |
| PID-108 | An invitation to an email is accepted only by an account whose confirmed email matches. It then holds the account ID, and the email is erased. | Review; tests | Open |

## Exceptions

An address may stay in a table when there is no account to refer to, as
with mail people send us. It is content, never a reference, and is erased
with the message. Each exception is listed with its reason in
`standards/email-columns.toml`, which the check reads.
