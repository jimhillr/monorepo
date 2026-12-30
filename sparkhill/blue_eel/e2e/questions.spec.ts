import { type Browser } from '@playwright/test';
import { expect, test } from './csp';
import { EXPERT_AGREEMENT, ManageWorker, missingTools } from './manage-worker';
import { TestTenant } from './test-tenant';
import { goToView } from './settings-panel';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * Questions for the experts (expert feedback phase 1, SPRK-024), against
 * the real API Worker as journey-expert.spec.ts runs it. An appointed
 * expert opens Questions from Start here, opens a practice question in the Practice lab
 * set up for it, comes back and answers it with a choice and a note. The
 * admin sees the answer and closes the question with an outcome, and the
 * expert finds it under Answered, with no answer form.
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
    if (process.env.CI) throw new Error(`the questions test needs ${missing.join(' and ')}`);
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

/** The admin, in a browser of their own, closes `question` with `outcome`. */
async function adminCloses(browser: Browser, baseURL: string, question: string, answer: string, outcome: string) {
  const context = await browser.newContext({ baseURL });
  const admin = await context.newPage();
  await connect(admin, tenant!, worker!, 'jim', ORIGIN);
  await signIn(admin);
  await expect(admin.locator('.actor-role')).toHaveText('Admin');
  await goToView(admin, /Questions/);
  const item = admin.locator('.question', { hasText: question });
  await expect(item).toContainText(answer);
  await item.getByLabel('Outcome, in your own words').fill(outcome);
  await item.getByRole('button', { name: 'Close the question' }).click();
  await expect(admin.getByRole('status').filter({ hasText: 'The question is closed' })).toBeVisible();
  await context.close();
}

test('an expert answers a question and the admin closes it with an outcome @req:SPRK-024 @eval:questions-expert-answers', async ({ page, browser, baseURL }) => {
  await connect(page, tenant!, worker!, 'ana', ORIGIN);
  await signIn(page);
  await expect(page.locator('.actor-role')).toHaveText('Expert');
  await expect(page).toHaveURL(/\/start-here$/);
  await page.getByRole('button', { name: 'Open the questions' }).click();
  await expect(page).toHaveURL(/\/questions$/);
  await expect(page.getByRole('heading', { name: 'Questions', level: 1 })).toBeVisible();

  // The practice question opens the Practice lab set up for it, unsaved.
  const question = 'help a young learner or distract them';
  let item = page.locator('.question', { hasText: question });
  await expect(item).toContainText('While drawing: on');
  await item.getByRole('button', { name: 'Try it in the Practice lab' }).click();
  await expect(page).toHaveURL(/\/practice-lab$/);
  await expect(page.locator('select[name="live-feedback"]')).toHaveValue('on');
  await expect(page.locator('select[name="tracing-check"]')).toHaveValue('curves');
  await expect(page.getByRole('status')).toContainText('Set up for the question');

  // Back to answer it: a choice and a note.
  await page.goBack();
  await expect(page).toHaveURL(/\/questions$/);
  item = page.locator('.question', { hasText: question });
  await item.getByRole('radio', { name: 'Distracts' }).check();
  await item.getByLabel('In your own words (if you like)').fill('The orange is a lot for a five-year-old.');
  await item.getByRole('button', { name: 'Send answer' }).click();
  await expect(page.getByRole('status')).toContainText('Your answer is saved');
  await expect(item.getByRole('list', { name: 'Answers' })).toContainText('The orange is a lot for a five-year-old.');
  // An expert can't close it.
  await expect(item.getByRole('button', { name: 'Close the question' })).toHaveCount(0);
  expect(worker!.query("SELECT question_id, choice FROM blue_eel_question_answers")).toEqual([
    { question_id: 'live-feedback-and-hints', choice: 'Distracts' },
  ]);

  await adminCloses(browser, baseURL!, question, 'The orange is a lot', 'Marking while drawing stays off by default.');

  // The expert's next look: under Answered, with the outcome and no form.
  await page.reload();
  await signIn(page);
  await goToView(page, /Questions/);
  await expect(page).toHaveURL(/\/questions$/);
  const answered = page.getByRole('region', { name: 'Answered' });
  await expect(answered).toContainText('Marking while drawing stays off by default.');
  await expect(answered.getByRole('button', { name: 'Send answer' })).toHaveCount(0);
});
