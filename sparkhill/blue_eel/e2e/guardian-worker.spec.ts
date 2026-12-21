import { expect, test, type Page } from './csp';
import { goToView } from './settings-panel';
import { ManageWorker, missingTools } from './manage-worker';
import { TestTenant } from './test-tenant';
import { AUDIENCE, connect as connectWorker, signIn } from './worker-sign-in';

/**
 * A guardian end to end (sparkhill decision 0006 items 2, 4 and 13): Blue
 * Eel under `dx serve` talks to the real API Worker under `wrangler dev`
 * (manage-worker.ts) with guardian sign-up on, and the Worker checks real
 * RS256 tokens from the stand-in tenant (test-tenant.ts), as it checks
 * Auth0's. Only Auth0's sign-in page is played here: it hands Blue Eel a
 * code, and the code is swapped for the tenant's token for that adult.
 *
 * A new adult signs in with the one sign-in (sparkhill decision 0008 item
 * 3), holds no role yet so is asked what brings them here, picks guardian,
 * says they are an adult, adds a learner, and from then on the Worker
 * names them a guardian; they start that learner's timed session, and the
 * Worker keeps exactly that. Someone who answers as a child is kept out.
 *
 * guardian-mode.spec.ts and learner-session.spec.ts cover the same pages
 * with the Worker mocked; this one proves the pages and the Worker agree.
 * When Blue Eel has personas (issues/flags-personas-4-blue-eel.md), these
 * run as the guardian persona.
 */

/** Blue Eel's own origin, the only one the tenant's token endpoint answers here. */
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.describe.configure({ mode: 'serial' });

test.beforeAll(async ({ baseURL }, testInfo) => {
  // One browser is enough: the Worker and what it keeps are the point.
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    // CI installs them (blue_eel's mise.toml); a sandbox without them leaves it to CI.
    if (process.env.CI) throw new Error(`the guardian test needs ${missing.join(' and ')}`);
    test.skip(true, `needs ${missing.join(' and ')}; PR CI runs it`);
  }
  // A cold build compiles test-tenant and the Worker first.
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

/** Plays Auth0 for `name` and sends Blue Eel's calls to the local Worker. */
const connect = (page: Page, name: string) => connectWorker(page, tenant!, worker!, name, ORIGIN);

/** A new account answers the welcome page's question as a guardian. */
async function pickGuardian(page: Page) {
  await expect(page).toHaveURL(/\/welcome$/);
  await page.getByRole('button', { name: /I'm a parent or guardian/ }).click();
  await expect(page).toHaveURL(/\/learners$/);
}

test('a new guardian adds a learner and starts their session, and the Worker keeps just that', async ({ page }) => {
  const auth = await connect(page, 'guardian');
  await signIn(page);
  // The Worker says a new account holds no role, so the welcome page asks.
  await pickGuardian(page);
  const view = page.getByRole('region', { name: 'My learners' });
  await expect(view).toContainText('Before you start');
  await view.getByLabel('What year were you born?').fill('1980');
  await view.getByRole('button', { name: 'Agree and continue' }).click();
  await view.getByLabel('Nickname').fill('Robin');
  await view.getByLabel(/Otter/).check();
  await view.getByRole('button', { name: 'Add learner' }).click();
  await expect(view.getByRole('img', { name: 'Otter' })).toBeVisible();

  const adults = worker!.query("SELECT guardian, blocked FROM blue_eel_adults WHERE sub = 'test|guardian'");
  expect(adults).toEqual([{ guardian: 1, blocked: 0 }]);
  const learners = worker!.query(
    "SELECT l.learner_id, l.nickname, l.avatar, l.consent_level FROM blue_eel_learners l JOIN blue_eel_guardians g USING (learner_id) WHERE g.guardian_sub = 'test|guardian'",
  );
  expect(learners).toHaveLength(1);
  expect(learners[0]).toMatchObject({ nickname: 'Robin', avatar: 'otter', consent_level: 0 });
  const learner = learners[0].learner_id as string;

  // The next sign-in, the Worker names a guardian: their home, My learners.
  await signIn(page);
  await expect(page).toHaveURL(/\/learners$/);
  await expect(page.locator('.actor-role')).toHaveText('Guardian');

  await goToView(page, /Start a session/);
  const start = page.getByRole('region', { name: 'Start a session' });
  await start.getByRole('radio', { name: 'Robin', exact: true }).check();
  await start.getByRole('radio', { name: '15 minutes' }).check();
  await start.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(start).toBeHidden();
  await expect(page.locator('.actor-chip')).toContainText('Robin');
  await expect(page.getByRole('region', { name: 'Learner session' })).toContainText('15 minutes left');
  // Guardian features are locked while the learner practices.
  await expect(page.locator('a[href="/settings"]')).toHaveCount(0);

  const started = worker!.query(
    `SELECT actor, detail FROM blue_eel_learner_history WHERE learner_id = '${learner}' AND event = 'learner_session_started'`,
  );
  expect(started).toHaveLength(1);
  expect(started[0].actor).toBe('test|guardian');

  // Every call carried the guardian's token, which never reached storage.
  expect(auth.length).toBeGreaterThan(0);
  expect(auth.every((a) => a?.startsWith('Bearer ey'))).toBe(true);
  const token = auth[0]!.slice('Bearer '.length);
  const stored = await page.evaluate(() => JSON.stringify({ ...localStorage }) + JSON.stringify({ ...sessionStorage }));
  expect(stored).not.toContain(token);
});

test('someone who answers as a child adds no learner and stays out', async ({ page }) => {
  await connect(page, 'young');
  await signIn(page);
  await pickGuardian(page);
  const view = page.getByRole('region', { name: 'My learners' });
  const thisYear = new Date().getUTCFullYear();
  await view.getByLabel('What year were you born?').fill(String(thisYear - 10));
  await view.getByRole('button', { name: 'Agree and continue' }).click();
  await expect(view.getByLabel('Nickname')).toHaveCount(0);

  expect(worker!.query("SELECT blocked FROM blue_eel_adults WHERE sub = 'test|young'")).toEqual([{ blocked: 1 }]);
  expect(worker!.query("SELECT learner_id FROM blue_eel_guardians WHERE guardian_sub = 'test|young'")).toEqual([]);
});

test('a guardian sees, saves, pauses and deletes a learner on Data, and the Worker keeps just that', async ({ page }) => {
  await connect(page, 'keeper');
  await signIn(page);
  await pickGuardian(page);
  const view = page.getByRole('region', { name: 'My learners' });
  await view.getByLabel('What year were you born?').fill('1982');
  await view.getByRole('button', { name: 'Agree and continue' }).click();
  await view.getByLabel('Nickname').fill('Kit');
  await view.getByLabel(/Fox/).check();
  await view.getByRole('button', { name: 'Add learner' }).click();
  await expect(view.getByRole('img', { name: 'Fox' })).toBeVisible();
  const kit = worker!.query(
    "SELECT learner_id FROM blue_eel_guardians WHERE guardian_sub = 'test|keeper'",
  )[0].learner_id as string;

  // Signed in again, the Worker names a guardian, whose left bar has Data.
  await signIn(page);
  await expect(page).toHaveURL(/\/learners$/);
  await goToView(page, /^Data/);
  const data = page.getByRole('region', { name: "Your learners' data" });
  await expect(data).toContainText('Nickname: Kit.');
  await expect(data).toContainText('You added this learner.');
  await expect(data).not.toContainText('test|');

  // The export is the Worker's zip, saved under its name.
  const download = page.waitForEvent('download');
  await data.getByRole('button', { name: "Save a copy of Kit's data" }).click();
  expect((await download).suggestedFilename()).toMatch(/^blue-eel-kit-\d{4}-\d{2}-\d{2}\.zip$/);

  await data.getByRole('button', { name: 'Pause Kit' }).click();
  await expect(data.getByRole('button', { name: 'Resume Kit' })).toBeVisible();
  expect(worker!.query(`SELECT paused FROM blue_eel_learners WHERE learner_id = '${kit}'`)).toEqual([{ paused: 1 }]);

  await data.getByRole('button', { name: 'Delete Kit…' }).click();
  await data.getByRole('button', { name: 'Yes, delete Kit' }).click();
  await expect(data).toContainText("You don't look after any learners yet");
  expect(worker!.query(`SELECT learner_id FROM blue_eel_learners WHERE learner_id = '${kit}'`)).toEqual([]);
  const events = worker!
    .query(`SELECT event FROM blue_eel_learner_history WHERE learner_id = '${kit}' ORDER BY at, rowid`)
    .map((r) => r.event);
  expect(events).toEqual(expect.arrayContaining(['exported', 'learner_paused', 'learner_deleted']));
});
