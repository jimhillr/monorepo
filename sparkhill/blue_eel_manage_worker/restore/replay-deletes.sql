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
