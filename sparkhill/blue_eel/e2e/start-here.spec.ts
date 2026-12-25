import { type Page } from '@playwright/test';
import { expect, test } from './csp';
import { EXPERT_AGREEMENT, ManageWorker, missingTools } from './manage-worker';
import { goToView } from './settings-panel';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * Start here (expert feedback phase 3, SPRK-026), against the real API
 * Worker as questions.spec.ts runs it. An appointed expert lands on it with
 * three steps to do. Each step's button opens its view set up for it, and
 * the page counts what they sent: an answer, a note on a letter at the
 * newest version, and tracings, but never someone else's.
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
    if (process.env.CI) throw new Error(`the Start here test needs ${missing.join(' and ')}`);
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
  worker.query(
    "INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at) VALUES ('test|ana', 'domain_expert', 'ana@test.invalid', 'test|jim', 1797033600)",
  );
  worker.query(`INSERT INTO blue_eel_expert_asks (sub, note, asked_at, declined_at, agreed_at, agreement) VALUES ('test|ana', NULL, NULL, NULL, 1797033600, ${EXPERT_AGREEMENT})`);
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** The step called `title`. */
function step(page: Page, title: string) {
  return page.getByRole('region', { name: title });
}

/** Keeps `count` tracings of `letters` uploaded by `sub`, as `/api/tracings` keeps them. */
function keepTracings(sub: string, letters: string, count: number) {
  const rows = Array.from(
    { length: count },
    (_, i) => `('${sub}-${letters}-${i}', 'v2', 0, '${letters}', 'Tracing', 'right', NULL, '{}', '${sub}', 1797033600, 'new')`,
  );
  worker!.query(
    `INSERT INTO blue_eel_tracings (id, version, aligned, expression, technique, label, reason, file, uploaded_by, at, state) VALUES ${rows.join(', ')}`,
  );
}

test('Start here opens each step and counts what the expert sent @req:SPRK-026 @eval:start-here-counts-what-they-sent', async ({ page }) => {
  // Someone else's tracings, which never count for Ana.
  keepTracings('test|jim', 'b', 12);
  await connect(page, tenant!, worker!, 'ana', ORIGIN);
  await signIn(page);
  await expect(page).toHaveURL(/\/start-here$/);
  for (const title of ['Answer the open questions', 'Look over the letters', 'Save and upload labeled tracings']) {
    await expect(step(page, title)).toContainText('To do');
  }

  // Answer one question.
  await step(page, 'Answer the open questions').getByRole('button', { name: 'Open the questions' }).click();
  await expect(page).toHaveURL(/\/questions$/);
  const item = page.locator('.question', { hasText: 'help a young learner or distract them' });
  await item.getByRole('radio', { name: 'Distracts' }).check();
  await item.getByRole('button', { name: 'Send answer' }).click();
  await expect(page.getByRole('status')).toContainText('Your answer is saved');

  // Leave a note on a letter: the step opens Letters at the newest version.
  await goToView(page, /Start here/);
  await expect(step(page, 'Answer the open questions')).toContainText("You've answered 1 of");
  await step(page, 'Look over the letters').getByRole('button', { name: 'Open the letters' }).click();
  await expect(page).toHaveURL(/\/lettering$/);
  await page.getByRole('button', { name: /capital G/i }).first().click();
  await page.getByRole('textbox').first().fill('The bar sits too low.');
  await page.getByRole('button', { name: 'Send note' }).click();
  await expect(page.getByText('The bar sits too low.').first()).toBeVisible();

  // The Practice lab opens on the check that labels and saves a tracing.
  await goToView(page, /Start here/);
  await expect(step(page, 'Look over the letters')).toContainText("You've left 1 note on");
  await expect(step(page, 'Look over the letters')).toContainText('Done');
  await step(page, 'Save and upload labeled tracings').getByRole('button', { name: 'Open the Practice lab' }).click();
  await expect(page).toHaveURL(/\/practice-lab$/);
  await expect(page.locator('select[name="tracing-check"]')).toHaveValue('compare');
  await expect(page.getByRole('status')).toContainText('Set up to save tracings');

  // Ten of one letter and one of another: one letter has enough.
  keepTracings('test|ana', 'a', 10);
  keepTracings('test|ana', 'b', 1);
  await goToView(page, /Start here/);
  const tracings = step(page, 'Save and upload labeled tracings');
  await expect(tracings).toContainText("You've uploaded 11 tracings. 1 of 52 letters have 10 or more.");
  await expect(tracings).toContainText('Started');
  await tracings.getByRole('button', { name: 'Upload tracings' }).click();
  await expect(page).toHaveURL(/\/tracings$/);
  // Wait for the list, so the page's call to the Worker ends before the test does.
  await expect(page.getByRole('table', { name: 'Uploaded tracings, newest first' })).toBeVisible();
});
