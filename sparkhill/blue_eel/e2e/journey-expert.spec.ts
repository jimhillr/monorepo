import { createAccount } from './age';
import { type Browser, type Page } from '@playwright/test';
import { expect, test } from './csp';
import { EXPERT_AGREEMENT, ManageWorker, missingTools } from './manage-worker';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * The expert's and the admin's journeys (sparkhill decision 0008 items 7
 * and 12), against the real API Worker as journey-guardian.spec.ts runs
 * it. A reading specialist makes an account from the landing page, picks
 * expert, and asks to join with a note; the page says Waiting. The admin
 * signs in to their home, Inbox, opens Experts, reads the note beside the request and
 * approves it. The expert's next sign-in shows the expert agreement
 * first, then Start here. Someone the admin declines sees
 * Not this time at their next sign-in.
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
    if (process.env.CI) throw new Error(`the expert journey needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  testInfo.setTimeout(15 * 60 * 1000);
  tenant = await TestTenant.start();
  worker = await ManageWorker.start(
    new URL(baseURL!).origin,
    { LEARNER_SHARING: 'off', AUTH0_ISSUER: tenant.issuer, AUTH0_AUDIENCE: AUDIENCE },
    ADMIN,
  );
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** A new account `name` makes an account from the landing page and asks to join as `called`, with `note`. */
async function askToJoin(page: Page, name: string, note: string, called: string) {
  await connect(page, tenant!, worker!, name, ORIGIN);
  await createAccount(page, 1975);
  await expect(page).toHaveURL(/\/welcome$/);
  await page.getByRole('button', { name: /I'm a reading or handwriting expert/ }).click();
  await expect(page).toHaveURL(/\/experts$/);
  const ask = page.getByRole('region', { name: 'Ask to join' });
  await expect(ask).toContainText('Blue Eel appoints its experts');
  await ask.getByLabel('About you').fill(note);
  // Who will see the name and the email, before they ask (PID-105).
  await expect(ask).toContainText(`Blue Eel's admin sees it, and ${name}@test.invalid, the email you signed in with.`);
  await ask.getByLabel('What should they call you?').fill(called);
  await ask.getByRole('button', { name: 'Ask to join' }).click();
  await expect(ask.getByRole('status')).toContainText('Waiting since');
  await expect(ask).toContainText(note);
  await expect(ask.getByLabel('About you')).toHaveCount(0);
}

/** The admin, in a browser of their own, answers `who`'s request with `button`. */
async function adminAnswers(browser: Browser, baseURL: string, who: string, note: string, button: 'Approve' | 'Decline') {
  const context = await browser.newContext({ baseURL });
  const admin = await context.newPage();
  await connect(admin, tenant!, worker!, 'jim', ORIGIN);
  await signIn(admin);
  await expect(admin.locator('.actor-role')).toHaveText('Admin');
  // The admin's home says how many wait, and opens who they are, each with their note.
  await expect(admin).toHaveURL(/\/admin$/);
  await admin.getByRole('link', { name: /^Access requests/ }).click();
  await expect(admin).toHaveURL(/\/experts$/);
  const row = admin.locator('.access-row', { hasText: `${who}@test.invalid` });
  await expect(row).toContainText(note);
  await row.getByRole('button', { name: button }).click();
  // Whatever the answer, the email went with the request (PID-103).
  await expect(admin.locator('.access-row', { hasText: `${who}@test.invalid` })).toHaveCount(0);
  expect(worker!.query(`SELECT sub FROM blue_eel_access_requests WHERE sub = 'test|${who}'`)).toEqual([]);
  await context.close();
}

test('a reading specialist asks to join, the admin approves, and the agreement comes first @req:SPRK-015 @eval:expert-journey', async ({ page, browser, baseURL }) => {
  const note = 'Reading specialist, K to 2. I teach letter formation every day.';
  await askToJoin(page, 'reader', note, 'Ms. Rivera');
  await adminAnswers(browser, baseURL!, 'reader', note, 'Approve');
  // The admin's label started from the name.
  expect(worker!.query("SELECT label FROM blue_eel_appointments WHERE sub = 'test|reader'")).toEqual([{ label: 'Ms. Rivera' }]);

  // The next sign-in: the expert agreement, before anything else.
  await signIn(page);
  await expect(page.locator('.actor-role')).toHaveText('Expert');
  await expect(page.getByRole('heading', { name: 'Welcome, expert' })).toBeVisible();
  await expect(page.getByRole('region', { name: 'The expert agreement' })).toContainText('You are 18 or over.');
  await page.getByRole('button', { name: 'I agree' }).click();
  await expect(page).toHaveURL(/\/start-here$/);
  await expect(page.getByRole('heading', { name: 'Start here', level: 1 })).toBeVisible();
  // Wait for the counts to load, so the page's call to the Worker ends before the test does.
  await expect(page.getByRole('region', { name: 'Answer the open questions' })).toContainText('To do');
  // The Worker keeps when they agreed, and the note went once Jim answered.
  const kept = () =>
    worker!.query("SELECT note, agreed_at IS NOT NULL AS agreed, agreement FROM blue_eel_expert_asks WHERE sub = 'test|reader'");
  expect(kept()).toEqual([{ note: null, agreed: 1, agreement: EXPERT_AGREEMENT }]);

  // The agreement changes (as if they accepted it before versions were
  // kept): their next sign-in says so, and they agree again.
  worker!.query("UPDATE blue_eel_expert_asks SET agreement = NULL WHERE sub = 'test|reader'");
  await signIn(page);
  await expect(page.getByRole('heading', { name: 'The expert agreement changed' })).toBeVisible();
  await page.getByRole('button', { name: 'I agree' }).click();
  await expect(page.getByRole('heading', { name: 'The expert agreement changed' })).toHaveCount(0);
  await expect(page.locator('.actor-role')).toHaveText('Expert');
  expect(kept()).toEqual([{ note: null, agreed: 1, agreement: EXPERT_AGREEMENT }]);
  // A page still asking the Worker when the test ends isn't a failure.
  await page.unrouteAll({ behavior: 'ignoreErrors' });
});

test('someone the admin declines sees Not this time at their next sign-in @req:SPRK-015 @eval:admin-journey', async ({ page, browser, baseURL }) => {
  const note = 'I like handwriting.';
  await askToJoin(page, 'pat', note, 'Pat');
  await adminAnswers(browser, baseURL!, 'pat', note, 'Decline');

  await signIn(page);
  await expect(page).toHaveURL(/\/experts$/);
  const ask = page.getByRole('region', { name: 'Ask to join' });
  await expect(ask.getByRole('status')).toContainText('Not this time');
  // They may ask again, with more about their work.
  await expect(ask.getByLabel('About you')).toBeVisible();
});
