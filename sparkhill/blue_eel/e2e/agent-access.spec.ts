import { type Page } from '@playwright/test';
import { expect, test } from './csp';
import { EXPERT_AGREEMENT, ManageWorker, missingTools } from './manage-worker';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect } from './worker-sign-in';

/**
 * An agent reads the experts' feedback (expert feedback phase 4, SPRK-032)
 * against the real API Worker, as whats-new.spec.ts runs it: it asks, the
 * admin opens its link, signs in and approves, and it reads the notes and
 * answers with nothing in them that says who an expert is, until the admin
 * revokes it. The agent's calls are the ones `chores feedback read` makes.
 */

const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
/** The stand-in tenant's user ID for the admin, `jim`. */
const ADMIN = 'test|jim';

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the agent access test needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  testInfo.setTimeout(15 * 60 * 1000);
  tenant = await TestTenant.start();
  worker = await ManageWorker.start(
    new URL(baseURL!).origin,
    { LEARNER_SHARING: 'off', AUTH0_ISSUER: tenant.issuer, AUTH0_AUDIENCE: AUDIENCE },
    ADMIN,
  );
  // Ana is an appointed expert who already accepted the agreement.
  worker.execute(
    `INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at) VALUES ('test|ana', 'domain_expert', 'ana@test.invalid', '${ADMIN}', 1797033600);
     INSERT INTO blue_eel_expert_asks (sub, note, asked_at, declined_at, agreed_at, agreement) VALUES ('test|ana', NULL, NULL, NULL, 1797033600, ${EXPERT_AGREEMENT});`,
  );
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** Calls the Worker as `name`, signed in with the stand-in tenant's token. */
async function as(name: 'ana' | 'jim', path: string, body: unknown): Promise<Response> {
  return fetch(`${worker!.origin}${path}`, {
    method: 'POST',
    headers: { authorization: `Bearer ${tenant!.token(name, AUDIENCE)}`, 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
}

/** Posts JSON to one of the agent's routes, with no sign-in. */
async function agentPosts(path: string, body: unknown): Promise<Response> {
  return fetch(`${worker!.origin}${path}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
}

/** Reads the feedback with `token`. */
async function agentReads(token: string): Promise<Response> {
  return fetch(`${worker!.origin}/api/agent/feedback`, { headers: { authorization: `Bearer ${token}` } });
}

/** What the page says about the request, in one card. */
function request(page: Page) {
  return page.getByRole('region', { name: 'An agent asks to read feedback' });
}

test('an agent reads the feedback once the admin approves, and never who wrote it @req:SPRK-032 @eval:agent-access-end-to-end', async ({ page }) => {
  // Ana leaves a note and an answer, signed with her name.
  const note = await as('ana', '/api/notes', {
    action: 'add', version: 'v2', letter: 'k', tags: ['shape'], name: 'Ana Example',
    text: 'The arm and leg should meet. Ask me at ana@test.invalid.',
  });
  expect(note.status).toBe(200);
  const answer = await as('ana', '/api/questions', {
    action: 'answer', question: 'live-feedback-and-hints', choice: 'Helps', text: 'It helps most learners.', name: 'Ana Example',
  });
  expect(answer.status).toBe(200);

  // An agent asks. Nothing opens until the admin says so.
  const asked = await agentPosts('/api/agent/access', { product: 'blue-eel', reason: 'What the experts say about k' });
  expect(asked.status).toBe(201);
  const { code, secret, approve_link: link } = await asked.json();
  const poll = async () => (await agentPosts('/api/agent/access/poll', { code, secret })).json();
  expect(await poll()).toMatchObject({ state: 'pending' });
  expect((await agentReads(secret)).status).toBe(401);
  // An expert can't let it in.
  expect((await as('ana', '/api/manage/agent-access', { action: 'approve', code })).status).toBe(403);
  expect(await poll()).toMatchObject({ state: 'pending' });

  // The admin opens the link, signs in and comes back to the same request.
  await connect(page, tenant!, worker!, 'jim', ORIGIN);
  await page.goto(link);
  await expect(page).toHaveURL(`${ORIGIN}/agent-access#${code}`);
  await expect(page.getByRole('heading', { level: 1, name: 'Agent access' })).toBeVisible();
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page).toHaveURL(`${ORIGIN}/agent-access#${code}`);
  await expect(request(page)).toContainText(code);
  await expect(request(page)).toContainText('What the experts say about k');
  await expect(request(page)).toContainText(
    "notes on letters, notes on practice, answers to questions, closed questions' outcomes, since",
  );
  await request(page).getByRole('button', { name: 'Approve' }).click();
  const grants = page.getByRole('region', { name: 'Who can read now' });
  await expect(grants).toContainText(code);

  // The agent collects its token, once, and reads.
  const granted = await poll();
  expect(granted).toMatchObject({ state: 'granted' });
  expect(await poll()).not.toHaveProperty('token');
  const read = await agentReads(granted.token);
  expect(read.status).toBe(200);
  const text = await read.text();
  const { items } = JSON.parse(text);
  expect(items).toHaveLength(2);
  for (const item of items) expect(item).toMatchObject({ role: 'expert', sender: 'expert-1', rank: 1 });
  const byKind = Object.fromEntries(items.map((item: { kind: string; item: object }) => [item.kind, item.item]));
  expect(byKind.letter).toMatchObject({ letter: 'k', version: 'v2', state: 'open', tags: ['shape'] });
  expect(byKind.letter.text).toContain('The arm and leg should meet.');
  expect(byKind.answer).toMatchObject({ question: 'live-feedback-and-hints', choice: 'Helps', text: 'It helps most learners.' });
  for (const who of ['test|', 'test.invalid', 'Ana', 'Example']) expect(text).not.toContain(who);

  // Revoke ends it at once.
  await grants.getByRole('button', { name: `Revoke ${code}` }).click();
  await expect(grants).toContainText('No agent can read feedback now.');
  expect((await agentReads(granted.token)).status).toBe(401);
  // Only hashes were ever kept.
  const kept = JSON.stringify(worker!.query('SELECT * FROM agent_requests, agent_grants'));
  expect(kept).not.toContain(secret);
  expect(kept).not.toContain(granted.token);
});
