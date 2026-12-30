import { type Browser, type Page } from '@playwright/test';
import { expect, test } from './csp';
import { EXPERT_AGREEMENT, ManageWorker, missingTools } from './manage-worker';
import { goToView } from './settings-panel';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * What's new for an expert and the admin (expert feedback phase 3,
 * SPRK-030), against the real API Worker as questions.spec.ts runs it. Ana
 * left a note and the admin answers it, moves it and answers a question.
 * The left bar counts both views, the lists mark what is new, a reload and
 * a new sign-in keep the marks, and the count goes once the view is opened.
 */

const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
/** The stand-in tenant's user ID for the admin, `jim`. */
const ADMIN = 'test|jim';
/** When Ana last opened both views, and when the admin wrote after it. */
const OPENED = 1797033600;

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the what's new test needs ${missing.join(' and ')}`);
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
    `INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at) VALUES ('test|ana', 'domain_expert', 'ana@test.invalid', 'test|jim', ${OPENED})`,
  );
  worker.query(`INSERT INTO blue_eel_expert_asks (sub, note, asked_at, declined_at, agreed_at, agreement) VALUES ('test|ana', NULL, NULL, NULL, ${OPENED}, ${EXPERT_AGREEMENT})`);
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** The left-bar item for `view`, with its count when it has one. */
function item(page: Page, view: string) {
  return page.locator('.menu-item-name', { hasText: new RegExp(`^${view}`) }).first();
}

/** Moves every opening, and when each question was first seen, back an hour. */
function anHourPasses() {
  for (const { questions } of worker!.query("SELECT questions FROM blue_eel_expert_opened WHERE sub = 'test|ana' AND view = 'questions'")) {
    const seen = Object.entries(JSON.parse(questions as string) as Record<string, number>).map(([id, at]) => [id, at - 3600]);
    worker!.query(`UPDATE blue_eel_expert_opened SET opened_at = opened_at - 3600, since = since - 3600, questions = '${JSON.stringify(Object.fromEntries(seen))}' WHERE sub = 'test|ana' AND view = 'questions'`);
  }
}

/** Signs `user` in, in a browser of their own. */
async function signedIn(browser: Browser, baseURL: string, user: 'ana' | 'jim') {
  const context = await browser.newContext({ baseURL });
  const page = await context.newPage();
  await connect(page, tenant!, worker!, user, ORIGIN);
  await signIn(page);
  return page;
}

test('counts and marks show what came in, and go once it is opened @req:SPRK-030 @eval:whats-new-counts-and-marks', async ({ browser, baseURL }) => {
  // Ana leaves a note, and has seen every question.
  const ana = await signedIn(browser, baseURL!, 'ana');
  await goToView(ana, /Letters/);
  await ana.getByRole('button', { name: /capital G/i }).first().click();
  await ana.getByRole('textbox').first().fill('The bar sits too low.');
  await ana.getByRole('button', { name: 'Send note' }).click();
  await expect(ana.getByText('The bar sits too low.').first()).toBeVisible();
  await goToView(ana, /Questions/);
  await expect(ana.locator('.news-mark').first()).toBeVisible();
  await expect(item(ana, 'Questions')).toHaveText('Questions');
  // An hour passes, so the next look is a new one.
  anHourPasses();

  // The admin hears of the note, on the page they land on and in the bar.
  const admin = await signedIn(browser, baseURL!, 'jim');
  // The first request made the admin's row, and their pages say so.
  const changed = admin.getByText('The admins changed in the last 14 days.');
  await expect(changed).toHaveCount(1);
  await expect(admin.getByText(/became the first admin/)).toBeVisible();
  await expect(admin.locator('.admin-news')).toHaveText('1 new note since you last looked.');
  await expect(item(admin, 'Feedback')).toHaveText('Feedback 1 new');
  await goToView(admin, /Feedback/);
  const note = admin.locator('.feedback-note', { hasText: 'The bar sits too low.' });
  await expect(note.locator('.news-mark')).toHaveText('New');
  await expect(admin.locator('.admin-news')).toHaveCount(0);
  await expect(item(admin, 'Feedback')).toHaveText('Feedback');

  // The admin takes it up and answers a question.
  await note.getByRole('button', { name: 'Mark taken up' }).click();
  await expect(note).toContainText('Taken up');
  await goToView(admin, /Questions/);
  const question = admin.locator('.question', { hasText: 'help a young learner or distract them' });
  await question.getByRole('radio', { name: 'Distracts' }).check();
  await question.getByRole('button', { name: 'Send answer' }).click();
  await expect(admin.getByRole('status').filter({ hasText: 'Your answer is saved' })).toBeVisible();
  await admin.context().close();

  // Ana's next look: counts in the bar, marks in the lists.
  await ana.reload();
  await signIn(ana);
  await expect(item(ana, 'Questions')).toHaveText('Questions 1 new');
  await expect(item(ana, 'Feedback')).toHaveText('Feedback 1 new');
  await goToView(ana, /Feedback/);
  await expect(ana.locator('.news-mark')).toHaveText('Changed');
  await expect(item(ana, 'Feedback')).toHaveText('Feedback');
  await expect(item(ana, 'Questions')).toHaveText('Questions 1 new');

  // A reload and a new sign-in keep the mark: the server has it.
  await ana.reload();
  await signIn(ana);
  await goToView(ana, /Feedback/);
  await expect(ana.locator('.news-mark')).toHaveText('Changed');

  // Only when, never what: one row a view for each account.
  expect(worker!.query('SELECT sub, view FROM blue_eel_expert_opened ORDER BY sub, view')).toEqual([
    { sub: 'test|ana', view: 'feedback' },
    { sub: 'test|ana', view: 'questions' },
    { sub: 'test|jim', view: 'feedback' },
    { sub: 'test|jim', view: 'questions' },
  ]);
  await ana.context().close();
});
