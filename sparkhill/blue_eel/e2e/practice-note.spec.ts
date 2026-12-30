import { type Browser, type Page } from '@playwright/test';
import { expect, test } from './csp';
import { EXPERT_AGREEMENT, ManageWorker, missingTools } from './manage-worker';
import { goToView, saveSettings } from './settings-panel';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * Notes on the practice (expert feedback phase 2, SPRK-025), against the
 * real API Worker as questions.spec.ts runs it. An appointed expert opens
 * practice from the Practice lab, writes a note on the practice page and
 * sends it with the setup it shows; then answers an open question the same
 * way. The admin finds the note under Feedback's Practice filter and marks
 * it done. A word someone typed, such as a learner's name, is never sent.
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
    if (process.env.CI) throw new Error(`the practice note test needs ${missing.join(' and ')}`);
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

/** The box on a practice page. */
function box(page: Page) {
  return page.getByRole('dialog', { name: 'Note on this practice' });
}

/** Opens the box and waits for the setup it will send. */
async function openBox(page: Page) {
  await page.getByRole('button', { name: 'Note on this practice' }).click();
  await expect(box(page).getByRole('list', { name: 'Practice setup' })).toBeVisible();
}

/** The admin, in a browser of their own, finds the note under Practice and marks it done. */
async function adminMarksDone(browser: Browser, baseURL: string, note: string) {
  const context = await browser.newContext({ baseURL });
  const admin = await context.newPage();
  await connect(admin, tenant!, worker!, 'jim', ORIGIN);
  await signIn(admin);
  await expect(admin.locator('.actor-role')).toHaveText('Admin');
  await goToView(admin, /Feedback/);
  const item = admin.locator('.feedback-note', { hasText: note });
  await expect(item).toContainText('While drawing: on');
  await admin.getByRole('button', { name: 'Letters', exact: true }).click();
  await expect(item).toHaveCount(0);
  await admin.getByRole('button', { name: 'Practice', exact: true }).click();
  await item.getByRole('button', { name: 'Mark done' }).click();
  await expect(admin.getByRole('status').filter({ hasText: 'The note is marked done.' })).toBeVisible();
  await context.close();
}

test('an expert leaves a note on the practice, with its setup and never a typed name @req:SPRK-025 @eval:practice-note-from-the-practice-page', async ({ page, browser, baseURL }) => {
  // This device's learner has a name, and it was typed as a word to
  // practice too. Neither may ever leave the device.
  await page.goto('/');
  await saveSettings(page, { student: 'Zoe', sequence: 'zoe' });

  await connect(page, tenant!, worker!, 'ana', ORIGIN);
  await signIn(page);
  await expect(page).toHaveURL(/\/start-here$/);
  const noteButton = page.getByRole('button', { name: 'Note on this practice' });

  // Practice not opened from the lab has no button.
  await page.getByRole('banner').getByRole('link', { name: 'Blue Eel' }).click();
  await page.getByRole('link', { name: 'Try a letter' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
  await expect(noteButton).toHaveCount(0);

  await goToView(page, /Practice lab/);
  await page.locator('select[name="live-feedback"]').selectOption('on');
  await page.locator('select[name="letters"]').selectOption('v1');
  await page.getByRole('button', { name: 'Save and try it' }).click();
  await expect(page).toHaveURL(/\/letter$/);
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByText('Try b')).toBeVisible();

  // Everything that is sent shows before it is.
  await openBox(page);
  for (const words of ['On screen: b', 'Lettering version v1 (rigid)', 'While drawing: on', 'Wide screen (1024 px or more), mouse']) {
    await expect(box(page)).toContainText(words);
  }
  // Closing it to look again keeps the words, and focus goes back.
  const note = 'The orange came too late to help.';
  await box(page).getByLabel('What did you find?').fill(note);
  await page.keyboard.press('Escape');
  await expect(box(page)).toHaveCount(0);
  await expect(noteButton).toBeFocused();
  await openBox(page);
  await expect(box(page).getByLabel('What did you find?')).toHaveValue(note);
  await box(page).getByRole('checkbox', { name: 'feedback while drawing' }).check();
  await box(page).getByRole('button', { name: 'Send note' }).click();
  await expect(box(page).getByRole('status')).toContainText('Your note is saved');

  const [kept] = worker!.query('SELECT kind, version, letter, tags, body, practice FROM blue_eel_feedback') as Record<string, string>[];
  expect(kept).toMatchObject({ kind: 'practice', version: 'v1', letter: 'b', tags: 'feedback while drawing', body: note });
  const setup = JSON.parse(kept.practice);
  expect(Object.keys(setup).sort()).toEqual(['input', 'modes', 'on_screen', 'width']);
  expect(setup).toMatchObject({ on_screen: 'b', width: 'wide', input: 'mouse' });
  expect(setup.modes['live-feedback']).toBe('on');

  // The same box answers an open question; the answer keeps the setup.
  await box(page).getByLabel('Does it answer a question?').selectOption('live-feedback-and-hints');
  await box(page).getByRole('radio', { name: 'Distracts' }).check();
  await box(page).getByRole('button', { name: 'Send answer' }).click();
  await expect(box(page).getByRole('status')).toContainText('Your answer is saved');
  const [answer] = worker!.query('SELECT question_id, choice, practice FROM blue_eel_question_answers') as Record<string, string>[];
  expect(answer).toMatchObject({ question_id: 'live-feedback-and-hints', choice: 'Distracts' });
  expect(JSON.parse(answer.practice)).toEqual(setup);
  await box(page).getByRole('button', { name: 'Close' }).click();

  // A typed word is never sent, and the box says so. Word practice isn't
  // in an expert's left bar, so go there as the browser's Back would.
  await page.evaluate(() => {
    history.pushState(history.state, '', '/word');
    window.dispatchEvent(new PopStateEvent('popstate', { state: history.state }));
  });
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByText('Try zoe')).toBeVisible();
  await openBox(page);
  await expect(box(page)).toContainText("The word on screen isn't sent");
  await box(page).getByLabel('What did you find?').fill('Words are too wide.');
  await box(page).getByRole('button', { name: 'Send note' }).click();
  await expect(box(page).getByRole('status')).toContainText('Your note is saved');
  const all = JSON.stringify(worker!.query('SELECT * FROM blue_eel_feedback'));
  expect(all).toContain('Words are too wide.');
  expect(all.toLowerCase()).not.toContain('zoe');

  await adminMarksDone(browser, baseURL!, note);
});
