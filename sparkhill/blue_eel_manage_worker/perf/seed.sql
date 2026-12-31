-- Seed for Blue Eel's API load evals (`mise run perf`, PERF-106), sized
-- past a year of the preview: 2,000 families of 2 learners, 500 notes on
-- the letters with 2 replies each (the most the page lists), and 1,500
-- uploaded tracings of about 2 KB (the page lists 1,000), and 600 answers
-- to the experts' questions with 1,200 replies. Loaded only into
-- the local D1 that `wrangler dev --local` uses, never into Cloudflare.
-- Every person is made up: the signed-in ones are the stand-in tenant's
-- `test|<name>` accounts (the perf task in ../mise.toml), and the admin,
-- `test|owner`, is made from AUTHZ_RELATIONSHIPS by the first request.

-- 12 appointed experts, the caller past the expert agreement, and 20
-- people asking to be one.
INSERT INTO blue_eel_appointments (sub, relation, label, email, appointed_by, appointed_at)
VALUES ('test|expert', 'domain_expert', 'Ana, school therapist', 'expert@test.invalid', 'test|owner', 1797033600);
-- `agreement` is docs/privacy/expert-agreement.toml's version: on an older
-- one the agent's read would be empty and measure nothing.
INSERT INTO blue_eel_expert_asks (sub, note, asked_at, declined_at, agreed_at, agreement)
VALUES ('test|expert', 'I teach reading.', 1797033500, NULL, 1797033700, 2);
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 11)
INSERT INTO blue_eel_appointments (sub, relation, label, email, appointed_by, appointed_at)
SELECT 'perf|expert' || i, 'domain_expert', 'Expert ' || i, 'expert' || i || '@test.invalid', 'test|owner', 1797033600 + i FROM n;
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20)
INSERT INTO blue_eel_access_requests (sub, name, email, requested_at)
SELECT 'perf|asks' || i, 'Asks ' || i, 'asks' || i || '@test.invalid', CAST(strftime('%s', 'now') AS INTEGER) - i FROM n;

-- The experts' notes and replies.
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
INSERT INTO blue_eel_feedback
  (id, version, aligned, letter, tags, body, author_sub, author_name, at, state, done_in, keep_out_of_repo)
SELECT 'note' || i, 'v2', i % 2, char(97 + i % 26), 'shape,order',
  'The curve joins the stem too low for a new writer. ' || hex(randomblob(75)),
  'perf|expert' || (1 + i % 11), 'Expert ' || (1 + i % 11), 1797033600 + i * 60, 'open', NULL, 0 FROM n;
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1000)
INSERT INTO blue_eel_feedback_replies (id, feedback_id, body, author_sub, author_name, at)
SELECT 'reply' || i, 'note' || (1 + i % 500), 'I see this too. ' || hex(randomblob(40)),
  'test|expert', 'Expert', 1797070000 + i * 60 FROM n;

-- A year of answers to the experts' questions (docs/expert-questions.toml;
-- a test checks each id is one of them), two replies each, and one question
-- closed. The caller sent 1 in 12, and last looked halfway through, so
-- what is new is counted over real rows.
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 600)
INSERT INTO blue_eel_question_answers (id, question_id, choice, body, author_sub, author_name, at)
SELECT 'answer' || i,
  CASE i % 3 WHEN 0 THEN 'live-feedback-and-hints' WHEN 1 THEN 'letters-newest-version' ELSE 'default-look' END,
  NULL, 'It helps once they know the letter. ' || hex(randomblob(75)),
  CASE i % 12 WHEN 0 THEN 'test|expert' ELSE 'perf|expert' || (i % 12) END,
  'Expert ' || (i % 12), 1797033600 + i * 60 FROM n;
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1200)
INSERT INTO blue_eel_question_replies (id, answer_id, body, author_sub, author_name, at)
SELECT 'answerreply' || i, 'answer' || (1 + i % 600), 'Mine too. ' || hex(randomblob(40)),
  'perf|expert' || (1 + i % 11), 'Expert ' || (1 + i % 11), 1797033700 + i * 60 FROM n;
INSERT INTO blue_eel_question_outcomes (question_id, body, closed_by_sub, closed_by_name, at)
VALUES ('default-look', 'We keep the look learners have.', 'test|owner', 'Admin', 1797060000);
INSERT INTO blue_eel_expert_opened (sub, view, opened_at, since, questions)
VALUES ('test|expert', 'questions', 1797051600, 1797050000,
    '{"live-feedback-and-hints":1797033600,"letters-newest-version":1797033600,"default-look":1797033600}'),
  ('test|expert', 'feedback', 1797051600, 1797050000, NULL);

-- An agent the admin let read them, for a day here; the token is 32 zeros.
INSERT INTO agent_grants
  (code, token_hash, reason, kinds, since, approved_at, expires_at, revoked_at)
VALUES ('PERF-0000', '84e0c0eafaa95a34c293f278ac52e45ce537bab5e752a00e6959a13ae103b65a',
  'Load eval', 'letter,practice,answer,outcome', 0, 1797033600000,
  CAST(strftime('%s', 'now') AS INTEGER) * 1000 + 86400000, NULL);

-- Uploaded tracings; the list leaves out the file itself.
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1500)
INSERT INTO blue_eel_tracings
  (id, version, aligned, expression, technique, label, reason, file, uploaded_by, at, state)
SELECT 'tracing' || i, 'v2', i % 2, char(97 + i % 26), 'Tracing',
  CASE i % 3 WHEN 0 THEN 'wrong' ELSE 'right' END, CASE i % 3 WHEN 0 THEN 'order' END,
  hex(randomblob(1000)), 'test|expert', 1797033600 + i * 60, 'new' FROM n;
-- Scored already, as a read finds them; the checks version is
-- sparkhill_tracing::agreement::CHECKS, and a test keeps it current.
INSERT INTO blue_eel_tracing_scores (tracing_id, checks, points, curves)
SELECT id, '94bfe317d40265c0', 1, label = 'right' FROM blue_eel_tracings;

-- Adults: a guardian, an educator, and 2,000 other families. The guardian
-- agreed to docs/privacy/learner-notice.toml as it is now (a test keeps the
-- version current): on an older one they can't start a session.
INSERT INTO blue_eel_adults
  (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
VALUES ('test|guardian', 1, 0, 0, 17, 1797033600, 'perf', 1797033600),
  ('test|educator', 0, 1, 0, 1, 1797033600, 'perf', 1797033600);
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 2000)
INSERT INTO blue_eel_adults
  (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
SELECT 'perf|adult' || i, 1, 0, 0, 1, 1797033600 + i, 'perf', 1797033600 + i FROM n;

-- Learners: 2 for each family, 3 for the guardian, 25 shared with the educator.
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 4000)
INSERT INTO blue_eel_learners
  (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
SELECT 'family' || i, 'Learner ' || i, 'fox', 0, 'perf|adult' || (1 + i % 2000), 1797033600 + i, 0 FROM n;
INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since)
SELECT learner_id, created_by, created_at FROM blue_eel_learners;
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3)
INSERT INTO blue_eel_learners
  (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
SELECT 'mine' || i, 'Robin ' || i, 'otter', 2, 'test|guardian', 1797033600 + i, 0 FROM n;
INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since)
SELECT learner_id, 'test|guardian', created_at FROM blue_eel_learners WHERE learner_id LIKE 'mine%';
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 25)
INSERT INTO blue_eel_learners
  (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
SELECT 'student' || i, 'Student ' || i, 'owl', 2, 'perf|adult' || i, 1797033600 + i, 0 FROM n;
INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since)
SELECT learner_id, created_by, created_at FROM blue_eel_learners WHERE learner_id LIKE 'student%';

-- Sharing: the guardian's 3 learners and 97 other families' each shared
-- with the expert (100 shares), one request waiting, and a grant to
-- another expert on every other family's learner.
INSERT INTO blue_eel_access_grants
  (grant_id, learner_id, grantee_sub, label, email, kind, scopes, approved_by, approved_at, expires_at, notice)
SELECT 'grant-' || learner_id,
  learner_id, CASE WHEN learner_id LIKE 'mine%' OR CAST(substr(learner_id, 7) AS INTEGER) BETWEEN 1 AND 97 THEN 'test|expert' ELSE 'perf|expert1' END,
  'Ana, school therapist', 'expert@test.invalid', 'expert', 'progress,drawings', created_by, created_at,
  CAST(strftime('%s', 'now') AS INTEGER) + 7776000, 10
FROM blue_eel_learners WHERE learner_id NOT LIKE 'student%';
INSERT INTO blue_eel_grant_requests
  (request_id, via, learner_id, grantee_sub, email, kind, scopes, asked_by, made_at, expires_at)
VALUES ('waiting', 'ask', 'mine1', 'perf|expert2', 'expert2@test.invalid', 'expert', 'progress',
  'test|guardian', 1797033600, CAST(strftime('%s', 'now') AS INTEGER) + 1209600);

-- The educator's 10 programs, and the 25 learners their families shared,
-- each with one of them.
WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10)
INSERT INTO blue_eel_programs
  (program_id, owner_sub, name, practice, technique, made_at, changed_at)
SELECT 'program' || i, 'test|educator', 'Week ' || i, 'b,d,p', 'Tracing', 1797033600 + i, 1797033600 + i FROM n;
INSERT INTO blue_eel_access_grants
  (grant_id, learner_id, grantee_sub, label, email, kind, scopes, approved_by, approved_at, expires_at, notice)
SELECT 'grant-' || learner_id, learner_id, 'test|educator', 'Ms. Rivera', 'educator@test.invalid', 'educator',
  'progress,programs,sessions', created_by, created_at,
  CAST(strftime('%s', 'now') AS INTEGER) + 7776000, 17
FROM blue_eel_learners WHERE learner_id LIKE 'student%';
INSERT INTO blue_eel_grant_programs (grant_id, learner_id, grantee_sub, guardian_sub, program_id, set_at)
SELECT 'grant-' || learner_id, learner_id, 'test|educator', created_by, 'program1', 1797033600
FROM blue_eel_learners WHERE learner_id LIKE 'student%';

-- Whether anyone waits too long, as the hourly run keeps it.
INSERT INTO blue_eel_waiting (id, counted_at, question_waits, admin_waits)
VALUES ('now', CAST(strftime('%s', 'now') AS INTEGER), 0, 0);
