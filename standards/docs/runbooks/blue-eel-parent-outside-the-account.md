# Help a parent whose child is in another adult's Blue Eel account

- **Kind:** on demand (a parent writes that their child is in someone
  else's Blue Eel account and they can't ask that adult)
- **Status:** ready, not yet rehearsed
- **Time:** about 30 minutes, over a few days of waiting for answers
- **Cost:** $0

## What it's for

[Risk decision 0005](../../../risk/docs/decisions/0005-privacy-requests-are-self-service.md)
section 4: a child's other parent may see, stop and delete what Blue Eel
keeps about the child. Blue Eel already gives every right to a second
guardian, so the way in is to make them one. The account's guardian does
that with **Invite another guardian**. This page is for when the parent
can't or won't ask them.

Two rules hold from the first message to the last:

- **Never say whether the child is on Blue Eel until the form is
  checked.** Not in words, and not by answering one person differently
  from another.
- **Seeing, stopping and deleting all wait for the form.** A false claim
  could erase a family's learner.

## Why a person

Whether a stranger is a child's parent is a judgment, and a wrong yes
shows a child's data to the wrong adult. Making the code writes to the live
database, which only a break-glass Jim starts may do. An agent may draft
the replies below, but never decides, and never runs the steps.

## Before you start

- You are signed in to the Cloudflare and Auth0 dashboards.
- You have read the lawyer's answer to question 4 of
  [the law page](../../../design_system/docs/privacy/requests-law.md#questions-for-a-lawyer)
  (what proof is enough, and whether the account's holder may or must be
  told), if it has come
  ([HUM-PRQ7](../../../issues/human/review-privacy-request-handling-with-a-lawyer.md)).
  Until it has, joining always shows the holder "Another guardian joined as
  a second guardian". If the parent says that could put anyone in danger,
  or that there is a court order, stop and ask a lawyer first.

## Steps

1. **Answer the first message**, the same way for everyone, within the 30
   days pane shows. The privacy inbox can't write to people, so send it from
   your own mail to the address pane shows. A question sent with **Ask for
   help** has no address: answer it there with the first paragraph, and ask
   them to write to `privacy@jimhillr.com`:

   > The quickest way is to ask the adult whose account it is to press
   > "Invite another guardian" on the child's card. You then see, stop and
   > delete everything yourself.
   >
   > If you can't ask them, fill in the form below and send it, as text,
   > to privacy@jimhillr.com from this address. Until we have checked it, we can't say whether Blue Eel keeps
   > anything about any child.

   Paste [the parent form](../../../sparkhill/docs/privacy/parent-form.txt)
   under it.
2. **Check the form when it comes back**, as a new request in pane. All of these must be true:
   - It came from the address you sent it to.
   - Every line is filled in, and the statement is there word for word,
     with a typed signature and a date.
   - Nothing in it contradicts the messages before it.

   If one isn't, ask for that line again, still without saying whether the
   child is on Blue Eel.
3. **Find the account.** In Auth0, **User Management > Users**, search for
   the holder's email or name and copy the **user_id**. In Cloudflare,
   **Storage & Databases > D1 > `jimhillr-blue-eel` > Console**:

   ```sql
   SELECT l.learner_id, l.nickname,
     (SELECT COUNT(*) FROM blue_eel_guardians c WHERE c.learner_id = l.learner_id) AS guardians
   FROM blue_eel_learners l JOIN blue_eel_guardians g ON g.learner_id = l.learner_id
   WHERE g.guardian_sub = '<user_id>';
   ```

   Go on only if exactly one learner has the form's nickname and
   `guardians` is 1. Otherwise go to
   [When you can't do it](#when-you-cant-do-it).
4. **Make the code**, on your own computer. The first line it prints is
   the code, the second its fingerprint, which is all the database keeps:

   ```bash
   code=$(LC_ALL=C tr -dc '23456789ABCDEFGHJKLMNPQRSTUVWXYZ' </dev/urandom | head -c 10)
   echo "$code"; printf %s "$code" | openssl dgst -sha256 -r | cut -d' ' -f1
   ```

5. **Let the code in**, in the same D1 console. It works once, for 14
   days, and the history says that Blue Eel made it, not the holder:

   ```sql
   INSERT INTO blue_eel_learner_codes (code_hash, kind, learner_id, made_by, expires_at)
   VALUES ('<fingerprint>', 'invite', '<learner_id>', '<user_id>', unixepoch() + 1209600);
   ```

   ```sql
   INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
   VALUES (lower(hex(randomblob(16))), unixepoch(), '<learner_id>', '', 'invite_made', 'parent form');
   ```

6. **Send the code** to the address the form came from: they open
   <https://blue-eel.jimhillr.com/join>, type it, sign in and accept. Then
   **Data**, in the left bar, shows everything Blue Eel keeps about the
   child, with **Pause** and **Delete**. They do what they asked for
   themselves, and the history records each step as theirs.
7. **Close the request** in pane as **Answered**. The inbox keeps the form
   with it for two years. Keep no copy elsewhere, and never put the child's
   nickname, an address or an ID in the repo.

### When you can't do it

No account, no such learner, more than one that fits, or two guardians
already (the most a learner can have). Answer them all the same way, so the
answer gives nothing away, and close the request:

> We checked your form and can't match it to one child we can add you to.
> That can mean we keep nothing, or that the nickname or the account is
> written another way. If you have another name or email for the account,
> reply and a person looks again. You can also complain to your state's
> attorney general or your country's privacy regulator.

If it was two guardians already, ask a lawyer before you do more: another
adult's place isn't yours to give away.

## Where secrets go

The code is a one-time secret. It goes only in the email to the parent;
the database keeps its fingerprint.

## Verify

- After step 5, <https://blue-eel.jimhillr.com/join> says what the code is
  for when you type it. Don't accept it.
- Once they joined, step 3's query says `guardians` is 2, and the code is
  gone from `blue_eel_learner_codes`.

## Undo or rotate

Before they join, take the code back:

```sql
DELETE FROM blue_eel_learner_codes WHERE code_hash = '<fingerprint>';
```

After they join, ask a lawyer before removing them. What they deleted
can't come back.
