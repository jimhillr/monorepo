import { TURNED_AWAY, answerAge } from './age';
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
 * These adults are real to the Worker, because a persona may not give
 * consent. The last test signs in as the guardian persona (auth_sdk
 * decision 0007): a tester with a learner of their own sees the sample
 * family in its place until they select Stop.
 */

/** Blue Eel's own origin, the only one the tenant's token endpoint answers here. */
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;

/** The stand-in tenant's account that is the Worker's admin. */
const ADMIN = 'jim';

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
  const vars = {
    LEARNER_SHARING: 'off',
    GUARDIAN_SIGN_UP: 'on',
    AUTH0_ISSUER: tenant.issuer,
    AUTH0_AUDIENCE: AUDIENCE,
  };
  worker = await ManageWorker.start(new URL(baseURL!).origin, vars, `test|${ADMIN}`);
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** Plays Auth0 for `name` and sends Blue Eel's calls to the local Worker. */
const connect = (page: Page, name: string) => connectWorker(page, tenant!, worker!, name, ORIGIN);

/** A new account of someone born in `year` answers the welcome page's questions as a guardian. */
async function pickGuardian(page: Page, year: number) {
  await expect(page).toHaveURL(/\/welcome$/);
  // It was made in another app, so the age question comes first.
  await answerAge(page, year);
  await page.getByRole('button', { name: /I'm a parent or guardian/ }).click();
  await expect(page).toHaveURL(/\/learners$/);
}

test('a new guardian adds a learner and starts their session, and the Worker keeps just that', async ({ page }) => {
  const auth = await connect(page, 'guardian');
  await signIn(page);
  // The Worker says a new account holds no role, so the welcome page asks.
  await pickGuardian(page, 1980);
  const view = page.getByRole('region', { name: 'My learners' });
  await expect(view).toContainText('Before you start');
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

test('a guardian on an older notice agrees to the newest before anything new @eval:guardian-newest-notice', async ({ page }) => {
  await connect(page, 'returning');
  await signIn(page);
  await pickGuardian(page, 1984);
  const view = page.getByRole('region', { name: 'My learners' });
  await view.getByRole('button', { name: 'Agree and continue' }).click();
  await view.getByLabel('Nickname').fill('Lou');
  await view.getByLabel(/Owl/).check();
  await view.getByRole('button', { name: 'Add learner' }).click();
  await expect(view.getByRole('img', { name: 'Owl' })).toBeVisible();

  // The notice changes: as if they had agreed to the one before.
  const kept = () => worker!.query("SELECT notice FROM blue_eel_adults WHERE sub = 'test|returning'")[0].notice as number;
  const newest = kept();
  worker!.query("UPDATE blue_eel_adults SET notice = notice - 1 WHERE sub = 'test|returning'");
  await signIn(page);
  await expect(page).toHaveURL(/\/learners$/);
  const changed = view.getByRole('region', { name: 'What Blue Eel keeps has changed' });
  await expect(changed).toContainText('Nothing new is kept until you agree');
  await expect(view.getByRole('button', { name: "Start Lou's session" })).toHaveCount(0);

  // Their rights don't wait for it.
  await goToView(page, /^Data/);
  const data = page.getByRole('region', { name: "Your learners' data" });
  await data.getByRole('button', { name: 'Pause Lou' }).click();
  await expect(data.getByRole('button', { name: 'Resume Lou' })).toBeVisible();

  await goToView(page, /^My learners/);
  await changed.getByRole('button', { name: 'Agree and continue' }).click();
  await expect(view.getByRole('button', { name: "Start Lou's session" })).toBeVisible();
  expect(kept()).toBe(newest);
});

test('someone under 18 is turned away, and nothing is kept about them @eval:guardian-child-stays-out', async ({ page }) => {
  await connect(page, 'young');
  await signIn(page);
  await expect(page).toHaveURL(/\/welcome$/);
  await answerAge(page, new Date().getUTCFullYear() - 10);
  await expect(page.getByRole('status').filter({ hasText: TURNED_AWAY })).toBeVisible();
  await expect(page.getByRole('button', { name: /I'm a parent or guardian/ })).toHaveCount(0);
  // Their account is a jimhillr one, so they are told where to delete it.
  await expect(page.getByRole('main').getByRole('link', { name: 'Your account' })).toHaveAttribute('href', '/account');

  // Coming back to the page doesn't ask another time.
  await goToView(page, /^Practice settings/);
  await page.goBack();
  await expect(page.getByLabel('What year were you born?')).toHaveCount(0);

  // Blue Eel keeps nothing about them.
  expect(worker!.query("SELECT sub FROM blue_eel_adults WHERE sub = 'test|young'")).toEqual([]);
  expect(worker!.query("SELECT event FROM blue_eel_learner_history WHERE actor = 'test|young'")).toEqual([]);
  expect(worker!.query("SELECT learner_id FROM blue_eel_guardians WHERE guardian_sub = 'test|young'")).toEqual([]);
});

test('a guardian sees, saves, pauses and deletes a learner on Data, and the Worker keeps just that @eval:guardian-data-page', async ({ page }) => {
  await connect(page, 'keeper');
  await signIn(page);
  await pickGuardian(page, 1982);
  const view = page.getByRole('region', { name: 'My learners' });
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

  // Kit practiced on this tablet, and so did a guest.
  await page.evaluate((id) => {
    for (const who of [`@${id}`, 'Ada']) localStorage.setItem(`blueeel.progress.letter.${who}`, '{}');
  }, kit);
  await data.getByRole('button', { name: 'Delete Kit…' }).click();
  await data.getByRole('button', { name: 'Yes, delete Kit' }).click();
  await expect(data).toContainText("You don't look after any learners yet");
  const practice = await page.evaluate(() => Object.keys(localStorage).filter((k) => k.startsWith('blueeel.progress.')));
  expect(practice).toEqual(['blueeel.progress.letter.Ada']);
  expect(worker!.query(`SELECT learner_id FROM blue_eel_learners WHERE learner_id = '${kit}'`)).toEqual([]);
  const events = worker!
    .query(`SELECT event FROM blue_eel_learner_history WHERE learner_id = '${kit}' ORDER BY at, rowid`)
    .map((r) => r.event);
  expect(events).toEqual(expect.arrayContaining(['exported', 'learner_paused', 'learner_deleted']));
});

test('a learner paused on a phone stops practicing on the tablet, and the Worker keeps nothing more @eval:guardian-pause-reaches-the-tablet', async ({ page, browser, baseURL }) => {
  await addLearner('two-devices', 'Pip');
  await page.clock.install();
  await connect(page, 'two-devices');
  // Ending the session signs out at Auth0, which comes back to this site.
  await page.route('https://account.jimhillr.com/oidc/logout**', (route) =>
    route.fulfill({ status: 302, headers: { location: `${ORIGIN}/` } }),
  );
  await signIn(page);
  await expect(page).toHaveURL(/\/learners$/);
  await goToView(page, /Start a session/);
  const start = page.getByRole('region', { name: 'Start a session' });
  await start.getByRole('radio', { name: 'Pip', exact: true }).check();
  await start.getByRole('radio', { name: '15 minutes' }).check();
  await start.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(page.locator('.actor-chip')).toContainText('Pip');

  // The Worker says the session may go on, so it does.
  const checked = page.waitForResponse((r) => r.request().postData()?.includes('"check"') ?? false);
  await page.clock.fastForward('03:01');
  expect((await checked).status()).toBe(200);
  await expect(page.locator('.actor-chip')).toContainText('Pip');

  const context = await browser.newContext({ baseURL });
  const phone = await context.newPage();
  await connect(phone, 'two-devices');
  await signIn(phone);
  await expect(phone).toHaveURL(/\/learners$/);
  await goToView(phone, /^Data/);
  const data = phone.getByRole('region', { name: "Your learners' data" });
  await data.getByRole('button', { name: 'Pause Pip' }).click();
  await expect(data.getByRole('button', { name: 'Resume Pip' })).toBeVisible();
  await context.close();

  await page.clock.fastForward('03:01');
  await expect(page.locator('.session-ended')).toBeVisible();
  await expect(page.locator('body')).not.toContainText('Pip');
});

/** Makes the account `name` a guardian with one real learner, as My learners does. */
async function addLearner(name: string, nickname: string) {
  const headers = {
    authorization: `Bearer ${tenant!.token(name, AUDIENCE)}`,
    'content-type': 'application/json',
    'cf-ipcountry': 'US',
  };
  const call = async (body?: object) => {
    const init = body ? { method: 'POST', headers, body: JSON.stringify(body) } : { headers };
    const answer = await fetch(`${worker!.origin}/api/guardian`, init);
    expect(answer.status, await answer.clone().text()).toBe(200);
    return answer.json();
  };
  const { notice } = await call();
  await call({ action: 'confirm_adult', role: 'guardian', birth_year: 1980, notice });
  await call({ action: 'add_learner', nickname, avatar: 'cat' });
}

test('the guardian persona shows the sample family, never a real learner, until Stop @persona:guardian', async ({ page }) => {
  // Building and calling test-tenant takes a few seconds each time.
  test.slow();
  // The account test-tenant uses for this persona, with a learner of its own.
  await addLearner('persona-guardian', 'Rosa');
  const name = await tenant!.persona('guardian', worker!.origin, AUDIENCE, ADMIN);
  expect(name).toBe('persona-guardian');

  await connect(page, name);
  await signIn(page);
  await expect(page).toHaveURL(/\/learners$/);
  const banner = page.getByRole('status', { name: 'Viewing as a persona' });
  await expect(banner).toContainText("You're seeing this app as Guardian");
  const view = page.getByRole('region', { name: 'My learners' });
  await expect(view).toContainText('Sample Ava');
  await expect(view).toContainText('Sample Ben');
  await expect(page.locator('body')).not.toContainText('Rosa');

  await banner.getByRole('button', { name: 'Stop' }).click();
  await expect(banner).toHaveCount(0);
  await goToView(page, /^My learners/);
  await expect(view).toContainText('Rosa');
  await expect(page.locator('body')).not.toContainText('Sample Ava');
});
