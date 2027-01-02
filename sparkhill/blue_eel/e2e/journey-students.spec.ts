import { answerAge } from './age';
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from './csp';
import { expectReadableInLook } from './in-the-look';
import { LEARNER_NOTICE, ManageWorker, missingTools } from './manage-worker';
import { goToView } from './settings-panel';
import { TestTenant } from './test-tenant';
import { trace } from './trace';
import { AUDIENCE, connect, signIn } from './worker-sign-in';

/**
 * One educator, one student (sparkhill decision 0002 item 6, decision 0006
 * item 10), against the real API Worker as journey-educator.spec.ts runs
 * it, with the `learner_sharing` flag on: an educator makes an invitation;
 * a parent opens it, makes an account and their child's profile, and
 * shares the child with that educator; the educator uploads the signed
 * consent form, and only then is the child theirs to teach, on a program
 * made for that child; the educator stops, and the child stays with the
 * parent. Then a child two educators teach practices on one's tablet, on
 * that educator's own program. No educator ever makes a profile for a child.
 */

/** Blue Eel's own origin, the only one the tenant's token endpoint answers here. */
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
/** The smallest thing the Worker takes for a signed form. */
const SIGNED = Buffer.from('%PDF-1.7 signed');

let worker: ManageWorker | undefined;
let tenant: TestTenant | undefined;

test.beforeAll(async ({ baseURL }, testInfo) => {
  test.skip(testInfo.project.name !== 'chromium', 'runs once, in the chromium project');
  const missing = missingTools();
  if (missing.length > 0) {
    if (process.env.CI) throw new Error(`the students journey needs ${missing.join(' and ')}`);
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
  // As the admin's Flags page writes it (/flags).
  worker.execute(
    "INSERT INTO blue_eel_flag_states (flag, state, set_by, set_at) VALUES ('learner_sharing', 'on', 'auth0|owner', 1797033600);",
  );
});

test.afterAll(async () => {
  await worker?.stop();
  tenant?.stop();
  worker = undefined;
  tenant = undefined;
});

/** Sends `body` to the Worker as `name`, as Blue Eel does, and answers the page. */
async function as(name: string, path: string, body: unknown): Promise<any> {
  const response = await fetch(`${worker!.origin}${path}`, {
    method: 'POST',
    headers: { authorization: `Bearer ${tenant!.token(name, AUDIENCE)}`, 'content-type': 'application/json', 'cf-ipcountry': 'US' },
    body: JSON.stringify(body),
  });
  const text = await response.text();
  expect(response.status, `${path} ${JSON.stringify(body)}: ${text}`).toBe(200);
  return JSON.parse(text);
}

/**
 * Fails on any serious or critical axe finding, or headings out of order,
 * and on words too faint in the design system look (src/look.rs).
 */
async function expectAccessible(page: Page, screen: string): Promise<void> {
  const results = await new AxeBuilder({ page }).disableRules(['meta-viewport']).analyze();
  const bad = results.violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical' || v.id === 'heading-order')
    .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`);
  expect(bad, screen).toEqual([]);
  await expectReadableInLook(page, screen);
}

test('a parent shares their own child with one educator, and keeps them when it ends @req:SPRK-007 @eval:student-journey', async ({ page, browser }) => {
  test.setTimeout(3 * 60 * 1000);
  await connect(page, tenant!, worker!, 'teacher', ORIGIN);
  await signIn(page);
  await answerAge(page, 1979);
  await page.getByRole('button', { name: /I teach/ }).click();
  await page.getByRole('button', { name: 'Agree and continue' }).click();

  // An invitation is all an educator can make: there is nowhere to add a child.
  const students = page.getByRole('region', { name: 'Your students' });
  await expect(students).toContainText('Nobody shares a learner with you yet.');
  await expect(page.getByLabel('Nickname')).toHaveCount(0);
  await students.getByLabel('What should they call you?').fill('Ms. Rivera');
  await students.getByRole('button', { name: 'Invite a family' }).click();
  await expect(students).toContainText('The invitation is ready, below.');
  const link = new URL((await students.locator('.invitation-link').textContent()) ?? '');
  await expectAccessible(page, 'an invitation for a family');

  // A parent opens it, makes their account and their child's profile, and
  // shares the child with that educator.
  const family = await browser.newContext({ baseURL: ORIGIN });
  const home = await family.newPage();
  await connect(home, tenant!, worker!, 'parent', ORIGIN);
  await home.goto(`${link.pathname}${link.hash}`);
  await home.getByRole('main').getByRole('button', { name: /^Sign in/ }).click();
  await home.getByLabel('What year were you born?').fill('1984');
  await home.getByRole('button', { name: 'Agree and continue' }).click();
  await home.getByLabel('Nickname').fill('Robin');
  await home.getByLabel(/Otter/).check();
  await home.getByRole('button', { name: 'Add learner' }).click();
  await expect(home.getByRole('main')).toContainText('For Robin.');
  await expect(home.getByRole('button', { name: 'Approve' })).toBeDisabled();
  await expectAccessible(home, 'a parent about to answer an educator');
  await home.getByLabel(/I'm their parent or legal guardian/).check();
  await home.getByRole('button', { name: 'Approve' }).click();
  await expect(home).toHaveURL(/\/sharing$/);
  // By the name the educator gave, with the email to check while it waits.
  await expect(home.getByRole('main')).toContainText('with Ms. Rivera, an educator');
  await expect(home.getByRole('main')).toContainText('Ms. Rivera signed in with teacher@test.invalid on ');
  await expect(home.getByRole('main')).toContainText('waiting for the signed form');

  // The educator sees who is waiting, and nothing is shared until the form
  // the parent signed is in.
  await signIn(page);
  await expect(page).toHaveURL(/\/students$/);
  const robin = students.getByRole('article', { name: 'Robin' });
  await expect(robin).toContainText('Nothing is shared until you upload the consent form they signed');
  await expect(robin.getByText('Practice with Robin')).toHaveCount(0);
  expect(worker!.query('SELECT grant_id FROM blue_eel_access_grants')).toEqual([]);
  await expectAccessible(page, 'a learner waiting for the signed form');
  await robin.getByLabel('Upload the signed consent form for Robin').setInputFiles({ name: 'signed.pdf', mimeType: 'application/pdf', buffer: SIGNED });
  await expect(robin).toContainText("Robin's signed form is in, and Robin is shared with you.");
  await expect(robin).toContainText('Shared with you until');
  // Every learner is one guardian's, and that guardian is the parent.
  expect(worker!.query('SELECT l.nickname, l.created_by, g.guardian_sub FROM blue_eel_learners l JOIN blue_eel_guardians g ON g.learner_id = l.learner_id')).toEqual([
    { nickname: 'Robin', created_by: 'test|parent', guardian_sub: 'test|parent' },
  ]);

  // A program made for Robin alone.
  await robin.getByText('Make a program for Robin').click();
  const form = robin.getByRole('form', { name: 'A program for Robin' });
  await form.getByLabel('Name').fill('For Robin');
  await form.getByLabel('Letters and words').fill('b, d');
  await form.getByRole('button', { name: 'Make the program' }).click();
  await expect(robin).toContainText('Robin practices For Robin with you now.');
  await expect(robin.locator('select[name="learner-program"]')).toHaveValue(/.+/);
  await expectAccessible(page, 'a student with a program');

  // The educator stops: Robin stays home.
  await robin.getByText('More for Robin').click();
  await robin.getByRole('button', { name: 'Stop teaching Robin' }).click();
  await robin.getByRole('button', { name: 'Yes, stop teaching Robin' }).click();
  await expect(students).toContainText('Robin is no longer shared with you, and stays with their family.');
  await expect(robin).toHaveCount(0);
  expect(worker!.query('SELECT nickname FROM blue_eel_learners')).toEqual([{ nickname: 'Robin' }]);
  // The request that held the educator's name and email is gone (PID-103).
  expect(worker!.query('SELECT * FROM blue_eel_grant_requests')).toEqual([]);
  await signIn(home);
  await expect(home.locator('.learner-card', { hasText: 'Robin' })).toBeVisible();
  await family.close();
});

test("a student two educators teach practices on one's tablet, on that educator's program @req:SPRK-007 @eval:student-practice", async ({ page }) => {
  test.setTimeout(3 * 60 * 1000);
  // Every request body Blue Eel sends to the Worker.
  const bodies: string[] = [];
  page.on('request', (request) => {
    if (request.url().startsWith('https://api.blue-eel.jimhillr.com/')) bodies.push(request.postData() ?? '');
  });
  // Shared as the first test does it, straight through the Worker: one
  // parent's Kit with two educators, each with a program for them.
  const notice = LEARNER_NOTICE;
  await as('kits-parent', '/api/guardian', { action: 'confirm_adult', role: 'guardian', birth_year: 1984, notice });
  const { learners } = await as('kits-parent', '/api/guardian', { action: 'add_learner', nickname: 'Kit', avatar: 'owl' });
  const kitsId = learners[0].id;
  for (const [name, letter] of [['kits-teacher', 'b'], ['kits-tutor', 'k']]) {
    await as(name, '/api/guardian', { action: 'confirm_adult', role: 'educator', birth_year: 1979, notice });
    const { code } = await as(name, '/api/grants', { action: 'follow_link', kind: 'educator', scopes: ['progress', 'programs', 'sessions'] });
    await as('kits-parent', '/api/grants', { action: 'accept_follow', code: code.code, learner: kitsId, notice });
    const [{ id }] = worker!.query(`SELECT request_id AS id FROM blue_eel_grant_requests WHERE grantee_sub = 'test|${name}'`);
    await as(name, '/api/grants', { action: 'confirm_consent', grant: id, form: SIGNED.toString('base64') });
    await as(name, '/api/programs', { action: 'make', name: `From ${name}`, practice: [letter], technique: 'Tracing', learner: kitsId });
  }

  await connect(page, tenant!, worker!, 'kits-teacher', ORIGIN);
  await signIn(page);
  await expect(page).toHaveURL(/\/students$/);
  const kit = page.getByRole('region', { name: 'Your students' }).getByRole('article', { name: 'Kit' });
  // The tutor set theirs last, and this educator's still stands.
  await expect(kit.locator('select[name="learner-program"] option:checked')).toHaveText('From kits-teacher');
  await expect(page.getByRole('main')).not.toContainText('kits-tutor');
  await kit.getByText('Practice with Kit').click();
  await kit.getByRole('radio', { name: '15 minutes' }).check();
  await expectAccessible(page, 'a student ready to practice');
  await kit.getByRole('button', { name: "Start Kit's practice" }).click();

  // Kit's practice, and nothing of the educator's.
  await expect(page.getByRole('region', { name: 'Learner session' })).toContainText('15 minutes left');
  await expect(page.getByRole('region', { name: 'Your students' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Start', exact: true }).click();
  await trace(page);
  await expect
    .poll(() => worker!.query('SELECT expression, tries, learner_id FROM blue_eel_grant_letters'))
    .toEqual([{ expression: 'b', tries: 1, learner_id: kitsId }]);
  const sent = bodies.filter((b) => b.includes('"action":"tried"'));
  expect(sent).toHaveLength(1);
  expect(Object.keys(JSON.parse(sent[0])).sort()).toEqual(['action', 'expression', 'learner', 'level', 'passed']);
  expect(bodies.join('\n')).not.toMatch(/Kit|"path"|"recording"/);

  // The educator signs in again, ends the session and sees how Kit did.
  await page.getByRole('button', { name: 'Grown-up' }).click();
  await expect(page.getByText('Educator features are on')).toBeVisible();
  await goToView(page, /My students/);
  await kit.getByRole('button', { name: 'See how Kit is doing' }).click();
  await expect(kit.getByRole('row', { name: /^b 1 [01] / })).toBeVisible();
  await expectAccessible(page, 'how a student is doing');
  await page.route('https://account.jimhillr.com/oidc/logout**', (route) => route.fulfill({ status: 200, body: 'signed out' }));
  await page.getByRole('button', { name: 'End session now' }).click();
  await expect
    .poll(() => worker!.query("SELECT event FROM blue_eel_learner_history WHERE event = 'educator_session_ended'"))
    .toHaveLength(1);
  // A page still asking the Worker when the test ends isn't a failure.
  await page.unrouteAll({ behavior: 'ignoreErrors' });
});
