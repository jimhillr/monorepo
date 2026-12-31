# product_db requirements

What product_db promises the products that keep people's data with it, and
the people whose data it is. The format and the rules are in
[standards/docs/evals.md](../../standards/docs/evals.md); the evals that
check each requirement are in [evals.toml](../evals.toml).

Drafted by an agent on 2026-12-29 from the [README](../README.md), the
[user guide](user/README.md), the [risk model](threat.toml),
[decision 0021](../../standards/docs/decisions/0021-tenant-scoped-product-data.md)
and [risk decision 0004](../../risk/docs/decisions/0004-self-serve-data-deletion.md).
The musts that have no check in production yet are in
[a to-do](../issues/requirements-production-proof.md).

## PRDB-001: Nothing a person types can change a query

- Priority: must
- Why: One crafted note must never read, change or delete someone else's
  data.
- Accept: only a plain statement on one declared table ever runs; what a
  person typed travels beside the query as a value and reads back exactly as
  typed; a second statement, a subquery, a join, an `OR`, a comment or a
  column the table doesn't declare is refused before it leaves the Worker.

## PRDB-002: A change is kept whole or not at all

- Priority: must
- Why: A half-saved change leaves a person's data wrong with nobody told.
- Accept: changes written together are all kept, or none is and the product
  gets an error; a row that was kept reads back as it was written.

## PRDB-003: One product can't use up every product's writes

- Priority: must
- Why: All our products share the account's 100,000 free rows written a day,
  so one that is spammed or broken could stop the others saving anything
  until midnight UTC.
- Accept: a product's writes past its daily budget (10,000 rows, which only
  Jim raises) are refused and change nothing; the product gets an error it
  can explain to the person; writes work again the next UTC day.

## PRDB-004: A deleted person's data is hidden at once, then erased

- Priority: must
- Why: **Delete my account** has to do what it says, and a mistake has to be
  fixable (PRIV-301 to PRIV-303).
- Accept: from the moment a person deletes, no ordinary read returns a row
  they own; for 90 days **Keep my account** brings every row back as it was;
  from day 90, or at once after **Erase now instead**, a daily sweep erases
  every row they own, going on the next day if it reaches half the day's
  budget; only a random ID, a hash of the account ID and the dates stay.

## PRDB-005: A product reaches only its own database

- Priority: must
- Why: Products are designed as separate companies (Jim, 2026-11-28), so one
  must never read or change another's data.
- Accept: the library opens only the database its Worker binds as `DB`; no
  query can attach or name another; no two products' Workers bind the same
  database.

## PRDB-006: Made-up rows and real rows never mix

- Priority: should
- Why: We try our apps as made-up people, and that must never show or change
  a real person's data.
- Accept: a session for one kind reads, changes and deletes only that kind's
  rows; saving a row whose key the other kind already has leaves the other
  kind's row as it was.

## PRDB-007: The live tables are the ones the product declared

- Priority: should
- Why: A missed or hand-made change to a database shows up as an error in
  front of a person.
- Accept: the migration is written from the declared tables; a table
  declared wrongly is refused before it ships; the live database's tables
  match the committed migrations.

## PRDB-008: We see a product nearing its limit before people do

- Priority: could
- Why: Jim should hear that a product is running out of room before anyone's
  change is refused.
- Accept: each product's rows written a day and database size are reported
  weekly, with a warning from 80% of either limit.

## PRDB-009: An email or name lasts only as long as the request it is on

- Priority: must
- Why: An email can change or pass to someone else, so a stored copy can
  reach the wrong person (Jim, 2026-12-24, PID-101 to PID-104).
- Accept: a product can keep an email or phone number only on a request or
  invitation, open for 30 days at most; approving, declining, withdrawing,
  accepting or running out of time erases the email and name in one write;
  an email change or a delete ends that account's open requests for good; no
  query finds a person by email or name.
