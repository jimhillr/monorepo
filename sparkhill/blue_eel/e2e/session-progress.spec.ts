import { expect, test } from './csp';
import { goToView } from './settings-panel';
import { EXPERT_AGREEMENT, LEARNER_NOTICE, ManageWorker, missingTools } from './manage-worker';
import { TestTenant } from './test-tenant';
import { trace } from './trace';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * A shared learner's practice reaches the expert (sparkhill decision 0006
 * item 5), against the real API
 * Worker as guardian-worker.spec.ts runs it, with learner sharing on.
 *
 * A guardian's learner Robin is shared with an appointed expert, Ana, by
 * a live grant carrying progress and drawings (set up in the Worker's
 * local D1: the grant pages have their own tests). The guardian starts
 * Robin's session; Robin traces a letter; Blue Eel sends it with the
 * guardian's token and Robin's ID, never the nickname, and the Worker
 * keeps it for the grant. Ana opens Robin and sees the progress table and
 * the drawing.
 */

const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const ROBIN = 'e2e-learner-robin';
const GRANT = 'e2e-grant-robin-ana';

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the session progress test needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  testInfo.setTimeout(15 * 60 * 1000);
  tenant = await TestTenant.start();
  worker = await ManageWorker.start(new URL(baseURL!).origin, {
    LEARNER_SHARING: 'on',
    GUARDIAN_SIGN_UP: 'on',
    AUTH0_ISSUER: tenant.issuer,
    AUTH0_AUDIENCE: AUDIENCE,
  });
  const now = Math.floor(Date.now() / 1000);
  const ends = now + 80 * 86_400;
  worker.execute(`
    INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
      VALUES ('test|guardian', 1, 0, 0, ${LEARNER_NOTICE}, ${now}, 'checkbox', ${now});
    INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
      VALUES ('${ROBIN}', 'Robin', 'otter', 2, 'test|guardian', ${now}, 0);
    INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('${ROBIN}', 'test|guardian', ${now});
    INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at)
      VALUES ('test|ana', 'domain_expert', 'ana@test.invalid', 'auth0|owner', ${now});
    INSERT INTO blue_eel_expert_asks (sub, agreed_at, agreement) VALUES ('test|ana', ${now}, ${EXPERT_AGREEMENT});
    INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by,
      approved_at, expires_at, notice) VALUES ('${GRANT}', '${ROBIN}', 'test|ana', 'ana@test.invalid', 'expert',
      'progress,drawings', 'test|guardian', ${now}, ${ends}, ${LEARNER_NOTICE});
  `);
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

test('a shared learner traces in their session and the expert opens their progress and drawing @eval:session-progress', async ({ page, browser, baseURL }) => {
  // Every request body Blue Eel sends to the Worker, to check the nickname is in none.
  const bodies: string[] = [];
  page.on('request', (request) => {
    if (request.url().startsWith('https://api.blue-eel.jimhillr.com/')) bodies.push(request.postData() ?? '');
  });
  await connect(page, tenant!, worker!, 'guardian', ORIGIN);
  await signIn(page);
  await expect(page).toHaveURL(/\/learners$/);
  await goToView(page, /Start a session/);
  const start = page.getByRole('region', { name: 'Start a session' });
  await start.getByRole('radio', { name: 'Robin', exact: true }).check();
  await start.getByRole('radio', { name: '15 minutes' }).check();
  await start.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(page.getByRole('region', { name: 'Learner session' })).toContainText('15 minutes left');

  // Robin traces the first letter of the course.
  await page.getByRole('button', { name: 'Start', exact: true }).click();
  await trace(page);
  await expect
    .poll(() => worker!.query(`SELECT expression, tries, passes FROM blue_eel_grant_letters WHERE grant_id = '${GRANT}'`))
    .toHaveLength(1);
  const [letter] = worker!.query(`SELECT expression, tries, learner_id FROM blue_eel_grant_letters WHERE grant_id = '${GRANT}'`);
  expect(letter).toMatchObject({ tries: 1, learner_id: ROBIN });
  expect(worker!.query(`SELECT COUNT(*) AS n FROM blue_eel_grant_drawings WHERE grant_id = '${GRANT}'`)).toEqual([{ n: 1 }]);
  const practice = bodies.filter((b) => b.includes('"action":"practice"'));
  expect(practice).toHaveLength(1);
  expect(practice[0]).toContain(`"learner":"${ROBIN}"`);
  expect(bodies.join('\n')).not.toContain('Robin');

  // Ana, in a browser of her own, opens Robin.
  const context = await browser.newContext({ baseURL });
  const ana = await context.newPage();
  await connect(ana, tenant!, worker!, 'ana', ORIGIN);
  await signIn(ana);
  // Experts land on Start here; the learners shared with them are a view away.
  await expect(ana).toHaveURL(/\/start-here$/);
  await goToView(ana, /Learners shared with me/);
  await expect(ana).toHaveURL(/\/shared-learners$/);
  await ana.getByRole('button', { name: 'Open Robin' }).click();
  const shown = ana.getByRole('region', { name: "Robin's practice" });
  await expect(shown.getByRole('row', { name: new RegExp(`^${letter.expression as string} 1 `) })).toBeVisible();
  await expect(shown.locator('.learner-drawing svg')).toHaveCount(1);
  await context.close();
});
