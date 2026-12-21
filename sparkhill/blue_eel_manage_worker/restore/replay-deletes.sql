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
DELETE FROM blue_eel_grant_requests WHERE request_id IN (
  SELECT detail FROM blue_eel_learner_history WHERE event = 'grant_declined'
);
