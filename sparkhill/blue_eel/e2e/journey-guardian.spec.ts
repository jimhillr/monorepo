import { expect, test } from './csp';
import { ManageWorker, missingTools } from './manage-worker';
import { TestTenant } from './test-tenant';
import { trace } from './trace';
import { AUDIENCE, connect } from './worker-sign-in';

/**
 * The guardian's journey (sparkhill decision 0008 items 5 and 12), against
 * the real API Worker as guardian-worker.spec.ts runs it: a family tries a
 * letter as a guest, then a grown-up makes an account from the landing
 * page, picks guardian, sets up the family in four steps on one page, and
 * brings the guest practice over to the learner they add, on the device
 * only. The first session then starts with that learner picked.
 */

/** Blue Eel's own origin, the only one the tenant's token endpoint answers here. */
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the guardian journey needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  testInfo.setTimeout(15 * 60 * 1000);
  tenant = await TestTenant.start();
  worker = await ManageWorker.start(new URL(baseURL!).origin, {
    LEARNER_SHARING: 'off',
    GUARDIAN_SIGN_UP: 'on',
    AUTH0_ISSUER: tenant.issuer,
    AUTH0_AUDIENCE: AUDIENCE,
  });
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** Everything Blue Eel keeps in this browser's localStorage. */
async function stored(page: import('@playwright/test').Page): Promise<Record<string, string>> {
  return page.evaluate(() => ({ ...localStorage }));
}

test('a guest family makes an account, sets up, brings their practice over and starts a session @eval:guardian-journey', async ({ page }) => {
  const auth = await connect(page, tenant!, worker!, 'family', ORIGIN);

  // A guest tries a letter, with no account.
  await page.goto('/');
  await page.getByRole('link', { name: 'Try a letter' }).click();
  await expect(page).toHaveURL(/\/letter$/);
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page);
  await expect(page.getByText('Great job!')).toBeVisible();
  const guest = Object.entries(await stored(page)).filter(([key]) => key.startsWith('blueeel.progress.letter.'));
  expect(guest.map(([key]) => key)).toEqual(['blueeel.progress.letter.Standard']);

  // A grown-up makes a free account from the landing page.
  await page.goto('/');
  await expect(page.getByRole('link', { name: 'Carry on with letters' })).toBeVisible();
  await page.getByRole('link', { name: 'Create a free account' }).click();
  await page.getByRole('button', { name: 'Sign in or create an account' }).click();
  await expect(page).toHaveURL(/\/welcome$/);
  await page.getByRole('button', { name: /I'm a parent or guardian/ }).click();
  await expect(page).toHaveURL(/\/learners$/);

  // Set up your family: four steps on one page.
  const setUp = page.getByRole('region', { name: 'Set up your family' });
  await expect(setUp).toContainText('Step 1 of 4: About you');
  await expect(setUp).toContainText('Step 2 of 4: What Blue Eel keeps');
  await setUp.getByLabel('What year were you born?').fill('1984');
  await setUp.getByRole('button', { name: 'Agree and continue' }).click();
  await expect(setUp).toContainText('Step 1 of 4, about you: done.');
  await setUp.getByLabel('Nickname').fill('Robin');
  await setUp.getByLabel(/Otter/).check();
  // One guest name has practice here, so bringing it over is offered, on.
  const bring = setUp.getByRole('checkbox', { name: /Bring over the practice already on this device/ });
  await expect(bring).toBeChecked();
  await expect(setUp).toContainText('Practice with no name typed');
  await setUp.getByRole('button', { name: 'Add learner' }).click();
  await expect(setUp).toContainText('Robin is added.');
  await expect(setUp.getByRole('status')).toContainText('nothing was sent');

  const learners = worker!.query(
    "SELECT l.learner_id FROM blue_eel_learners l JOIN blue_eel_guardians g USING (learner_id) WHERE g.guardian_sub = 'test|family'",
  );
  expect(learners).toHaveLength(1);
  const id = learners[0].learner_id as string;
  // The guest's practice is now Robin's too, on this device only.
  const after = await stored(page);
  expect(after[`blueeel.progress.letter.@${id}`]).toBe(guest[0][1]);
  expect(after['blueeel.progress.letter.Standard']).toBe(guest[0][1]);

  // Step 4 opens the session form with Robin picked.
  await setUp.getByRole('button', { name: "Start Robin's session" }).click();
  await expect(page).toHaveURL(/\/session$/);
  const start = page.getByRole('region', { name: 'Start a session' });
  await expect(start.getByRole('radio', { name: 'Robin', exact: true })).toBeChecked();
  await start.getByRole('radio', { name: '15 minutes' }).check();
  await start.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(page.getByRole('region', { name: 'Learner session' })).toContainText('15 minutes left');
  expect(
    worker!.query(`SELECT actor FROM blue_eel_learner_history WHERE learner_id = '${id}' AND event = 'learner_session_started'`),
  ).toEqual([{ actor: 'test|family' }]);
  // The choices are kept for Robin's next Start on My learners.
  const choices = JSON.parse((await stored(page))[`blueeel.session_choices.@${id}`] ?? '{}');
  expect(choices).toMatchObject({ level: 'Letters', minutes: 15 });

  // The token never reached storage, and nothing about the guest was sent.
  expect(auth.every((a) => a?.startsWith('Bearer ey'))).toBe(true);
  const token = auth[0]!.slice('Bearer '.length);
  expect(JSON.stringify(await stored(page))).not.toContain(token);
});
