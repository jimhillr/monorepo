-- Replays the guardians' deletes and pauses after a D1 restore (sparkhill
-- decision 0006 items 7 and 9), before the Worker serves again. Run it
-- once the history rows from before the restore are back in
-- blue_eel_learner_history (restore/README.md). Every statement only
-- deletes or sets what the history says a guardian already deleted or
-- set, so running it twice changes nothing. Tests in src/guardians and
-- src/closing run this file on SQLite.
--
-- product_db_deletions holds the accounts deleted and not yet erased, as
-- saved before the restore (restore/README.md step 4).

-- A learner deleted: every row about them.
DELETE FROM blue_eel_learner_codes WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);
DELETE FROM blue_eel_guardians WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);
DELETE FROM blue_eel_learners WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);

-- A guardian who left a learner (deleting their account while another
-- guardian stays), unless they joined again later. A closed account's
-- codes go too; its place with a learner is only hidden, at the end.
DELETE FROM blue_eel_learner_codes WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE ((h.event = 'guardian_left' AND h.learner_id = blue_eel_learner_codes.learner_id)
      OR h.event = 'account_closed')
    AND h.actor = blue_eel_learner_codes.made_by
    AND h.at >= blue_eel_learner_codes.expires_at - 1209600
);
DELETE FROM blue_eel_guardians WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'guardian_left'
    AND h.learner_id = blue_eel_guardians.learner_id
    AND h.actor = blue_eel_guardians.guardian_sub
    AND h.at >= blue_eel_guardians.since
);

-- An account deleted, unless the adult answered the adult question again
-- afterwards.
DELETE FROM blue_eel_adults WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_adults.sub
    AND h.at >= blue_eel_adults.confirmed_at
);

-- Pauses: each learner as their newest pause or resume left them.
UPDATE blue_eel_learners SET paused = (
  SELECT CASE h.event WHEN 'learner_paused' THEN 1 ELSE 0 END
  FROM blue_eel_learner_history h
  WHERE h.learner_id = blue_eel_learners.learner_id
    AND h.event IN ('learner_paused', 'learner_resumed')
  ORDER BY h.at DESC, h.event DESC
  LIMIT 1
)
WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.learner_id = blue_eel_learners.learner_id
    AND h.event IN ('learner_paused', 'learner_resumed')
);

-- Grants and requests (rights phase 3, sparkhill decision 0006 item 5).
-- A deleted learner's.
DELETE FROM blue_eel_access_grants WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);
DELETE FROM blue_eel_grant_requests WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);

-- Those a leaving guardian approved or asked for, unless approved or
-- asked again afterwards.
DELETE FROM blue_eel_access_grants WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE ((h.event = 'guardian_left' AND h.learner_id = blue_eel_access_grants.learner_id)
      OR h.event = 'account_closed')
    AND h.actor = blue_eel_access_grants.approved_by
    AND h.at >= blue_eel_access_grants.approved_at
);
DELETE FROM blue_eel_grant_requests WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE ((h.event = 'guardian_left' AND h.learner_id = blue_eel_grant_requests.learner_id)
      OR h.event = 'account_closed')
    AND h.actor = blue_eel_grant_requests.asked_by
    AND h.at >= blue_eel_grant_requests.made_at
);

-- Those a deleted account held or made.
DELETE FROM blue_eel_access_grants WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event IN ('account_deleted', 'account_closed')
    AND h.learner_id = ''
    AND h.actor = blue_eel_access_grants.grantee_sub
    AND h.at >= blue_eel_access_grants.approved_at
);
DELETE FROM blue_eel_grant_requests WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event IN ('account_deleted', 'account_closed')
    AND h.learner_id = ''
    AND h.actor IN (blue_eel_grant_requests.grantee_sub, blue_eel_grant_requests.asked_by)
    AND h.at >= blue_eel_grant_requests.made_at
);

-- Grants ended (by a guardian, the grantee or the admin removing an
-- expert) and requests declined: the history's detail is their ID.
DELETE FROM blue_eel_access_grants WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'grant_revoked'
    AND h.detail = blue_eel_access_grants.grant_id
    AND h.at >= blue_eel_access_grants.approved_at
);
DELETE FROM blue_eel_grant_requests WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'grant_declined'
    AND h.detail = blue_eel_grant_requests.request_id
    AND h.at >= blue_eel_grant_requests.made_at
);
-- A grant still waiting for its signed form, stopped: its ID is the
-- grant's, so a later wait for the same pair stays.
DELETE FROM blue_eel_grant_requests WHERE via = 'consent' AND EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'grant_revoked'
    AND h.detail = blue_eel_grant_requests.request_id
    AND h.at >= blue_eel_grant_requests.made_at
);

-- Signed consent forms (consent level 2, Jim 2026-12-21): they go with
-- their grant, the learner, a leaving guardian and a deleted account.
DELETE FROM blue_eel_consent_forms WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);
DELETE FROM blue_eel_consent_forms WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE ((h.event = 'guardian_left' AND h.learner_id = blue_eel_consent_forms.learner_id)
      OR h.event = 'account_closed')
    AND h.actor = blue_eel_consent_forms.guardian_sub
    AND h.at >= blue_eel_consent_forms.confirmed_at
);
DELETE FROM blue_eel_consent_forms WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event IN ('account_deleted', 'account_closed')
    AND h.learner_id = ''
    AND h.actor = blue_eel_consent_forms.grantee_sub
    AND h.at >= blue_eel_consent_forms.confirmed_at
);
DELETE FROM blue_eel_consent_forms WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'grant_revoked'
    AND h.detail = blue_eel_consent_forms.form_id
    AND h.at >= blue_eel_consent_forms.confirmed_at
);

-- Programs (sparkhill decision 0002 item 7). A deleted learner's.
DELETE FROM blue_eel_learner_programs WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);

-- A program taken off a learner, unless set again afterwards.
DELETE FROM blue_eel_learner_programs WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'program_cleared'
    AND h.learner_id = blue_eel_learner_programs.learner_id
    AND h.at >= blue_eel_learner_programs.set_at
);

-- A program its maker removed.
DELETE FROM blue_eel_programs WHERE program_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'program_removed'
);

-- Every program of an account deleted, unless made afterwards.
DELETE FROM blue_eel_programs WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_programs.owner_sub
    AND h.at >= blue_eel_programs.made_at
);

-- And off every learner practicing a program that is gone.
DELETE FROM blue_eel_learner_programs WHERE program_id NOT IN (
  SELECT program_id FROM blue_eel_programs
);

-- Practice kept for a grant (blue_eel_grant_letters and
-- blue_eel_grant_drawings, src/grants/practice.rs): it goes with the
-- learner, the grant, a leaving guardian who approved it and a deleted
-- grantee's account. Only what was kept before the delete.
DELETE FROM blue_eel_grant_letters WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);
DELETE FROM blue_eel_grant_drawings WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);
DELETE FROM blue_eel_grant_letters WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'grant_revoked'
    AND h.detail = blue_eel_grant_letters.grant_id
    AND h.at >= blue_eel_grant_letters.last_at
);
DELETE FROM blue_eel_grant_drawings WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'grant_revoked'
    AND h.detail = blue_eel_grant_drawings.grant_id
    AND h.at >= blue_eel_grant_drawings.at
);
DELETE FROM blue_eel_grant_letters WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE ((h.event = 'guardian_left' AND h.learner_id = blue_eel_grant_letters.learner_id)
      OR h.event = 'account_closed')
    AND h.actor = blue_eel_grant_letters.guardian_sub
    AND h.at >= blue_eel_grant_letters.last_at
);
DELETE FROM blue_eel_grant_drawings WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE ((h.event = 'guardian_left' AND h.learner_id = blue_eel_grant_drawings.learner_id)
      OR h.event = 'account_closed')
    AND h.actor = blue_eel_grant_drawings.guardian_sub
    AND h.at >= blue_eel_grant_drawings.at
);
DELETE FROM blue_eel_grant_letters WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event IN ('account_deleted', 'account_closed')
    AND h.learner_id = ''
    AND h.actor = blue_eel_grant_letters.grantee_sub
    AND h.at >= blue_eel_grant_letters.last_at
);
DELETE FROM blue_eel_grant_drawings WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event IN ('account_deleted', 'account_closed')
    AND h.learner_id = ''
    AND h.actor = blue_eel_grant_drawings.grantee_sub
    AND h.at >= blue_eel_grant_drawings.at
);

-- Schools (rights phase 6, src/schools.rs). A learner who left a class,
-- deleted or claimed: a link is made only with a new learner, so an ended
-- one never comes back.
DELETE FROM blue_eel_school_learners WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history
  WHERE event IN ('learner_deleted', 'school_link_ended')
);

-- A class a teacher deleted, as each class of a school year is.
DELETE FROM blue_eel_classes WHERE class_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'class_deleted'
);

-- A school ended, with its classes and who acted for it; and a teacher
-- who left one, unless they joined again afterwards.
DELETE FROM blue_eel_classes WHERE school_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'school_ended'
);
DELETE FROM blue_eel_school_educators WHERE school_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'school_ended'
);
DELETE FROM blue_eel_schools WHERE school_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'school_ended'
);
DELETE FROM blue_eel_school_educators WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'school_educator_left'
    AND h.detail = blue_eel_school_educators.school_id
    AND h.actor = blue_eel_school_educators.educator_sub
    AND h.at >= blue_eel_school_educators.since
);

-- And the class's progress and picture codes, which last only as long as
-- the link and the class.
DELETE FROM blue_eel_class_letters WHERE learner_id NOT IN (
  SELECT learner_id FROM blue_eel_school_learners
);
DELETE FROM blue_eel_class_picture_codes WHERE class_id NOT IN (
  SELECT class_id FROM blue_eel_classes
);

-- Retention and guardian email (rights phase 4, src/retention.rs). The
-- sweep's own deletes follow from the clock, so its next run deletes them
-- again; these follow the guardians' deletes.
DELETE FROM blue_eel_mail_outbox WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
);
DELETE FROM blue_eel_mail_outbox WHERE to_sub IN (
  SELECT actor FROM blue_eel_learner_history
  WHERE event IN ('account_deleted', 'account_closed') AND learner_id = ''
);
DELETE FROM blue_eel_adult_seen WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_adult_seen.sub
    AND h.at >= blue_eel_adult_seen.seen_at
);

-- Schools (src/schools.rs): one that ended, with its classes, and a
-- teacher who left one or deleted their account, unless they joined again.
DELETE FROM blue_eel_school_learners WHERE learner_id IN (
  SELECT learner_id FROM blue_eel_learner_history WHERE event = 'learner_deleted'
) OR school_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'school_ended'
);
DELETE FROM blue_eel_classes WHERE school_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'school_ended'
);
DELETE FROM blue_eel_school_educators WHERE school_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'school_ended'
) OR EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE ((h.event = 'school_educator_left' AND h.detail = blue_eel_school_educators.school_id)
      OR h.event = 'account_deleted')
    AND h.learner_id = ''
    AND h.actor = blue_eel_school_educators.educator_sub
    AND h.at >= blue_eel_school_educators.since
);
DELETE FROM blue_eel_schools WHERE school_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'school_ended'
);

-- What a deleted account kept as an expert, or as somebody who asked to be
-- one (src/closing.rs), unless made afterwards.
DELETE FROM blue_eel_expert_asks WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_expert_asks.sub
    AND h.at >= COALESCE(blue_eel_expert_asks.agreed_at, blue_eel_expert_asks.asked_at, 0)
);
DELETE FROM blue_eel_feedback WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_feedback.author_sub
    AND h.at >= blue_eel_feedback.at
);
DELETE FROM blue_eel_feedback_replies WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_feedback_replies.author_sub
    AND h.at >= blue_eel_feedback_replies.at
);
DELETE FROM blue_eel_question_answers WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_question_answers.author_sub
    AND h.at >= blue_eel_question_answers.at
);
DELETE FROM blue_eel_question_replies WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_question_replies.author_sub
    AND h.at >= blue_eel_question_replies.at
);
DELETE FROM blue_eel_tracings WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_tracings.uploaded_by
    AND h.at >= blue_eel_tracings.at
);
DELETE FROM blue_eel_appointments WHERE relation <> 'admin' AND EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_appointments.sub
    AND h.at >= blue_eel_appointments.appointed_at
);
-- An admin who deleted only their Blue Eel data is still one, without an
-- email address. One whose whole account was erased goes, unless every
-- admin was: Blue Eel always has one (migration 0037), so the last erased
-- one's row stays and names nobody.
UPDATE blue_eel_appointments SET email = '' WHERE relation = 'admin' AND EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_appointments.sub
    AND h.at >= blue_eel_appointments.appointed_at
);
CREATE TABLE replay_erased_admins AS
SELECT a.sub, MAX(d.at) AS at
FROM blue_eel_appointments a
JOIN blue_eel_learner_history c
  ON c.event = 'account_closed' AND c.learner_id = '' AND c.actor = a.sub AND c.at >= a.appointed_at
JOIN blue_eel_learner_history d
  ON d.event = 'account_deleted' AND d.learner_id = '' AND d.actor = a.sub AND d.at >= c.at
WHERE a.relation = 'admin' AND NOT EXISTS (
  SELECT 1 FROM blue_eel_learner_history k
  WHERE k.event = 'account_kept' AND k.learner_id = '' AND k.actor = a.sub AND k.at > c.at
)
GROUP BY a.sub;
UPDATE blue_eel_appointments SET sub = 'deleted-admin', appointed_by = 'deleted-admin'
WHERE sub = (SELECT sub FROM replay_erased_admins ORDER BY at DESC, sub LIMIT 1)
  AND NOT EXISTS (
    SELECT 1 FROM blue_eel_appointments
    WHERE relation = 'admin' AND sub NOT IN (SELECT sub FROM replay_erased_admins)
  );
DELETE FROM blue_eel_appointments WHERE sub IN (SELECT sub FROM replay_erased_admins);
DROP TABLE replay_erased_admins;
DELETE FROM blue_eel_access_requests WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_access_requests.sub
    AND h.at >= blue_eel_access_requests.requested_at
);
DELETE FROM blue_eel_flag_users WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_flag_users.sub
    AND h.at >= blue_eel_flag_users.set_at
);

-- Accounts deleted with their 90 days still running (src/closing.rs):
-- hidden again, each until they keep it or it is erased. One kept since
-- the restore point is shown again.
UPDATE blue_eel_adults SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_adults.sub
);
UPDATE blue_eel_guardians SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_guardians.guardian_sub
);
UPDATE blue_eel_programs SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_programs.owner_sub
);
UPDATE blue_eel_school_educators SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_school_educators.educator_sub
);
UPDATE blue_eel_adult_seen SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_adult_seen.sub
);
UPDATE blue_eel_expert_asks SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_expert_asks.sub
);
UPDATE blue_eel_feedback SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_feedback.author_sub
);
UPDATE blue_eel_feedback_replies SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_feedback_replies.author_sub
);
UPDATE blue_eel_question_answers SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_question_answers.author_sub
);
UPDATE blue_eel_question_replies SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_question_replies.author_sub
);
UPDATE blue_eel_tracings SET deleted_at = (
  SELECT requested_at FROM product_db_deletions WHERE owner = blue_eel_tracings.uploaded_by
);

-- What was parked for an account erased since goes.
DELETE FROM blue_eel_parked_access WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_parked_access.sub
    AND h.at >= COALESCE(row ->> 'appointed_at', row ->> 'requested_at', row ->> 'set_at')
);
-- Their appointment, request and flags are parked out of the admin's
-- sight, and put back for an account kept since the restore point.
INSERT OR IGNORE INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at)
SELECT sub, row ->> 'relation', row ->> 'email', row ->> 'appointed_by', row ->> 'appointed_at'
FROM blue_eel_parked_access
WHERE row ->> 'kind' = 'appointment'
  AND sub NOT IN (SELECT owner FROM product_db_deletions WHERE owner IS NOT NULL);
INSERT OR IGNORE INTO blue_eel_access_requests (sub, email, requested_at)
SELECT sub, row ->> 'email', row ->> 'requested_at'
FROM blue_eel_parked_access
WHERE row ->> 'kind' = 'request'
  AND sub NOT IN (SELECT owner FROM product_db_deletions WHERE owner IS NOT NULL);
INSERT OR IGNORE INTO blue_eel_flag_users (sub, flag, choice, expires_at, set_by, set_at, why)
SELECT sub, row ->> 'flag', row ->> 'choice', row ->> 'expires_at', row ->> 'set_by',
  row ->> 'set_at', row ->> 'why'
FROM blue_eel_parked_access
WHERE row ->> 'kind' = 'flag'
  AND sub NOT IN (SELECT owner FROM product_db_deletions WHERE owner IS NOT NULL);
DELETE FROM blue_eel_parked_access
WHERE sub NOT IN (SELECT owner FROM product_db_deletions WHERE owner IS NOT NULL);
-- The last admin whose account is closed keeps their row, which lets
-- nobody in while the account is closed.
CREATE TABLE replay_kept_admin AS
SELECT sub FROM blue_eel_appointments WHERE relation = 'admin'
ORDER BY sub IN (SELECT owner FROM product_db_deletions WHERE owner IS NOT NULL),
  (SELECT MAX(requested_at) FROM product_db_deletions WHERE owner = blue_eel_appointments.sub) DESC,
  sub
LIMIT 1;
INSERT OR IGNORE INTO blue_eel_parked_access (id, sub, row)
SELECT 'appointment-' || sub, sub, json_object('kind', 'appointment', 'relation', relation,
  'email', email, 'appointed_by', appointed_by, 'appointed_at', appointed_at)
FROM blue_eel_appointments WHERE sub IN (SELECT owner FROM product_db_deletions)
  AND sub NOT IN (SELECT sub FROM replay_kept_admin);
INSERT OR IGNORE INTO blue_eel_parked_access (id, sub, row)
SELECT 'request-' || sub, sub, json_object('kind', 'request', 'email', email,
  'requested_at', requested_at)
FROM blue_eel_access_requests WHERE sub IN (SELECT owner FROM product_db_deletions);
INSERT OR IGNORE INTO blue_eel_parked_access (id, sub, row)
SELECT 'flag-' || flag || '-' || sub, sub, json_object('kind', 'flag', 'flag', flag,
  'choice', choice, 'expires_at', expires_at, 'set_by', set_by, 'set_at', set_at, 'why', why)
FROM blue_eel_flag_users WHERE sub IN (SELECT owner FROM product_db_deletions);
DELETE FROM blue_eel_appointments WHERE sub IN (SELECT owner FROM product_db_deletions)
  AND sub NOT IN (SELECT sub FROM replay_kept_admin);
DROP TABLE replay_kept_admin;
DELETE FROM blue_eel_access_requests WHERE sub IN (SELECT owner FROM product_db_deletions);
DELETE FROM blue_eel_flag_users WHERE sub IN (SELECT owner FROM product_db_deletions);
-- When they last opened Questions and Feedback goes with a delete.
DELETE FROM blue_eel_expert_opened WHERE sub IN (SELECT owner FROM product_db_deletions);
DELETE FROM blue_eel_expert_opened WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_expert_opened.sub
    AND h.at >= blue_eel_expert_opened.opened_at
);
