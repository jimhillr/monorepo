-- Replays the guardians' deletes and pauses after a D1 restore (sparkhill
-- decision 0006 items 7 and 9), before the Worker serves again. Run it
-- once the history rows from before the restore are back in
-- blue_eel_learner_history (restore/README.md). Every statement only
-- deletes or sets what the history says a guardian already deleted or
-- set, so running it twice changes nothing. A src/guardians test runs
-- this file on SQLite.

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
-- guardian stays), unless they joined again later.
DELETE FROM blue_eel_learner_codes WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'guardian_left'
    AND h.learner_id = blue_eel_learner_codes.learner_id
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
  WHERE h.event = 'guardian_left'
    AND h.learner_id = blue_eel_access_grants.learner_id
    AND h.actor = blue_eel_access_grants.approved_by
    AND h.at >= blue_eel_access_grants.approved_at
);
DELETE FROM blue_eel_grant_requests WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'guardian_left'
    AND h.learner_id = blue_eel_grant_requests.learner_id
    AND h.actor = blue_eel_grant_requests.asked_by
    AND h.at >= blue_eel_grant_requests.made_at
);

-- Those a deleted account held or made.
DELETE FROM blue_eel_access_grants WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_access_grants.grantee_sub
    AND h.at >= blue_eel_access_grants.approved_at
);
DELETE FROM blue_eel_grant_requests WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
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
  WHERE h.event = 'guardian_left'
    AND h.learner_id = blue_eel_consent_forms.learner_id
    AND h.actor = blue_eel_consent_forms.guardian_sub
    AND h.at >= blue_eel_consent_forms.confirmed_at
);
DELETE FROM blue_eel_consent_forms WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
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
  WHERE h.event = 'guardian_left'
    AND h.learner_id = blue_eel_grant_letters.learner_id
    AND h.actor = blue_eel_grant_letters.guardian_sub
    AND h.at >= blue_eel_grant_letters.last_at
);
DELETE FROM blue_eel_grant_drawings WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'guardian_left'
    AND h.learner_id = blue_eel_grant_drawings.learner_id
    AND h.actor = blue_eel_grant_drawings.guardian_sub
    AND h.at >= blue_eel_grant_drawings.at
);
DELETE FROM blue_eel_grant_letters WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_grant_letters.grantee_sub
    AND h.at >= blue_eel_grant_letters.last_at
);
DELETE FROM blue_eel_grant_drawings WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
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
  WHERE event = 'account_deleted' AND learner_id = ''
);
DELETE FROM blue_eel_adult_seen WHERE EXISTS (
  SELECT 1 FROM blue_eel_learner_history h
  WHERE h.event = 'account_deleted'
    AND h.learner_id = ''
    AND h.actor = blue_eel_adult_seen.sub
    AND h.at >= blue_eel_adult_seen.seen_at
);
