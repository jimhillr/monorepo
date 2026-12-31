import { expect, test, type Page } from './csp';
import { readFileSync } from 'node:fs';
import { mockAccount } from './account';
import { mockExpert } from './expert';
import { goToView } from './settings-panel';

/**
 * Guardian-approved grants in Blue Eel (sparkhill decision 0006 item 5,
 * rights phase 3; src/components/grants.rs, src/pages/join/grants.rs,
 * src/experts/learners/held.rs) with Auth0 and the API Worker mocked: a
 * request waits first on My learners and the guardian approves it after
 * reading what sharing keeps, shares by an expert's email from Sharing,
 * and approves an expert's follow link on /join; an expert makes their
 * follow link. The Worker's own tests hold what it does with each action
 * (blue_eel_manage_worker/src/grants/tests.rs).
 */

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://api.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};
const KEEPS = 'While a learner shares: the newest 3 drawings of each letter or word.';
const NOTICE = [
  { level: 0, says: 'For each learner you add: a nickname, the picture they tap to start.' },
  { level: 2, says: KEEPS },
];
const ROBIN = { id: 'l-robin', nickname: 'Robin', avatar: 'otter', consent_level: 2, guardians: 1 };
const END = 1798243200;

const json = (status: number, body: unknown) => ({
  status,
  headers: { ...CORS, 'content-type': 'application/json' },
  body: JSON.stringify(body),
});

/** Mocks Auth0 and the Worker for an account with `roles`; returns every grants action sent. */
async function mock(page: Page, roles: string[]): Promise<unknown[]> {
  const actions: unknown[] = [];
  let waiting = [
    { id: 'r1', learner: 'l-robin', nickname: 'Robin', email: 'ana@example.com', kind: 'expert', scopes: ['drawings'], expires_at: END },
  ];
  const given: Record<string, unknown>[] = [];
  let signsIn: unknown = undefined;
  let code: unknown = undefined;
  await page.addInitScript(() => localStorage.setItem('blueeel.dev.guardian', 'on'));
  await mockAccount(page, { roles: () => roles });
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', 'code-1');
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(json(200, { access_token: 'token-1', token_type: 'Bearer', expires_in: 3600 }));
  });
  await page.route(`${API}/learner/session`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(json(200, { learners: [ROBIN], lengths: [15, 30, 45, 60], running: [] }));
  });
  await page.route(`${API}/guardian`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(
      json(200, {
        open: true,
        notice: 5,
        notice_items: NOTICE,
        adult: { guardian: true, educator: false, confirmed_at: 1797033600 },
        learners: [ROBIN],
      }),
    );
  });
  await page.route(`${API}/join`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(json(200, { kind: 'follow_learner', expires_at: END }));
  });
  await page.route(`${API}/grants`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    code = undefined;
    signsIn = undefined;
    if (request.method() === 'POST') {
      const action = request.postDataJSON();
      actions.push(action);
      if (action.action === 'approve') {
        const asked = waiting.find((w) => w.id === action.request)!;
        waiting = waiting.filter((w) => w.id !== action.request);
        given.push({ ...asked, id: 'g1', label: action.label, approved_at: 1797033600, expires_at: 1804809600 });
      }
      if (action.action === 'set_label') given[0].label = action.label;
      if (action.action === 'show_email') signsIn = { grant: action.grant, email: 'ana@new.example' };
      if (action.action === 'follow_link') code = { kind: 'follow_learner', code: 'K7M2QX9PWR', expires_at: END };
    }
    await route.fulfill(json(200, { notice: 5, waiting, given, held: [], ...(code ? { code } : {}), ...(signsIn ? { signs_in_with: signsIn } : {}) }));
  });
  return actions;
}

async function signIn(page: Page, path: string): Promise<void> {
  await page.goto(path);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page).toHaveURL(new RegExp(`${path}$`));
}

test('a request waits first on My learners and is approved after reading what sharing keeps', async ({ page }) => {
  const actions = await mock(page, ['guardian']);
  await signIn(page, '/learners');
  const requests = page.getByRole('region', { name: '1 request waits for you' });
  await expect(requests).toContainText('ana@example.com, as an expert, asks to see Robin\'s drawings.');
  await expect(requests).toContainText(KEEPS);
  await requests.getByRole('button', { name: 'Approve sharing Robin with ana@example.com' }).click();
  await expect(requests).toHaveCount(0);
  expect(actions).toEqual([{ action: 'approve', request: 'r1', notice: 5 }]);
});

test('a share shows the name its guardian gave, renames it and looks up the email', async ({ page }) => {
  const actions = await mock(page, ['guardian']);
  await signIn(page, '/sharing');
  const requests = page.getByRole('region', { name: '1 request waits for you' });
  await requests.getByLabel('What do you call them?').fill('Ana, school therapist');
  await requests.getByRole('button', { name: 'Approve sharing Robin with ana@example.com' }).click();
  const shared = page.getByRole('region', { name: 'Shared now' });
  await expect(shared).toContainText('Robin shares drawings with Ana, school therapist, an expert');
  await expect(shared).not.toContainText('@');
  await shared.getByRole('button', { name: 'Rename Ana, school therapist' }).click();
  const field = shared.getByLabel('What do you call them?');
  await expect(field).toHaveValue('Ana, school therapist');
  await field.fill('Ana');
  await shared.getByRole('button', { name: 'Save' }).click();
  await expect(shared).toContainText('with Ana, an expert');
  await shared.getByRole('button', { name: 'Show current email of Ana' }).click();
  await expect(shared.getByRole('status')).toHaveText('Ana signs in with ana@new.example now.');
  expect(actions).toEqual([
    { action: 'approve', request: 'r1', label: 'Ana, school therapist', notice: 5 },
    { action: 'set_label', grant: 'g1', label: 'Ana' },
    { action: 'show_email', grant: 'g1' },
  ]);
});

test('a guardian shares by email only after ticking that they approve', async ({ page }) => {
  const actions = await mock(page, ['guardian']);
  await signIn(page, '/sharing');
  const form = page.locator('form.share-by-email');
  await form.getByLabel("Expert's email").fill('ana@example.com');
  await expect(form.getByRole('button', { name: 'Share', exact: true })).toBeDisabled();
  await form.getByLabel(/newest 3 of each/).check();
  await form.getByLabel(/I've read what sharing keeps/).check();
  await form.getByRole('button', { name: 'Share', exact: true }).click();
  await expect.poll(() => actions).toEqual([
    { action: 'share', learner: 'l-robin', email: 'ana@example.com', scopes: ['progress', 'drawings'], notice: 5 },
  ]);
});

test('a guardian approves an expert\'s follow link on /join for one learner', async ({ page }) => {
  const actions = await mock(page, ['guardian']);
  await page.goto('/join#code=K7M2QX9PWR');
  await expect(page.getByRole('heading', { name: 'Share a learner with an expert or educator' })).toBeVisible();
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.getByRole('main')).toContainText('For Robin.');
  await expect(page.getByRole('button', { name: 'Approve' })).toBeDisabled();
  await page.getByLabel(/I've read what sharing keeps/).check();
  await page.getByRole('button', { name: 'Approve' }).click();
  await expect(page).toHaveURL(/\/sharing$/);
  expect(actions).toEqual([{ action: 'accept_follow', code: 'K7M2QX9PWR', learner: 'l-robin', notice: 5 }]);
});

test('an expert makes their follow link on Learners shared with me', async ({ page }) => {
  const actions: unknown[] = [];
  await page.goto('/');
  await mockExpert(page);
  await page.route(`${API}/grants`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    let code = {};
    if (request.method() === 'POST') {
      actions.push(request.postDataJSON());
      code = { code: { kind: 'follow_learner', code: 'K7M2QX9PWR', expires_at: END } };
    }
    await route.fulfill(json(200, { notice: 5, waiting: [], given: [], held: [], ...code }));
  });
  await goToView(page, /Sign in/);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.locator('.actor-role')).toHaveText('Expert');
  await goToView(page, /Learners shared with me/);
  const held = page.getByRole('region', { name: 'Shared by their guardian' });
  await expect(held).toContainText('Make your follow link');
  await held.getByLabel('What should they call you?').fill('Ana Ruiz');
  await held.getByRole('button', { name: 'Make my follow link' }).click();
  await expect(held).toContainText('/join#code=K7M2QX9PWR');
  expect(actions).toEqual([{ action: 'follow_link', kind: 'expert', scopes: ['progress', 'drawings'], name: 'Ana Ruiz' }]);
});

test('a share waits for the signed form: the guardian downloads it, and nothing opens yet', async ({ page }) => {
  await mock(page, ['guardian']);
  await page.route(`${API}/grants`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(
      json(200, {
        notice: 7,
        waiting: [],
        given: [
          { id: 'g3', learner: 'l-robin', nickname: 'Robin', email: 'ana@example.com', kind: 'expert', scopes: ['progress', 'drawings'], approved_at: 1797033600, expires_at: END, waiting_for_form: true },
        ],
        held: [],
      }),
    );
  });
  await signIn(page, '/sharing');
  const waiting = page.locator('.grant-waiting-form');
  await expect(waiting).toContainText('Robin is waiting for the signed form: you approved sharing progress and drawings with ana@example.com, an expert.');
  await expect(waiting.getByRole('button', { name: /Renew/ })).toHaveCount(0);
  const download = page.waitForEvent('download');
  await waiting.getByRole('button', { name: 'Download the consent form for Robin' }).click();
  const file = await download;
  expect(file.suggestedFilename()).toBe('blue-eel-consent-form-robin-expert.txt');
  const text = readFileSync(await file.path(), 'utf8');
  expect(text).toContain('Learner (the nickname you gave them on Blue Eel): Robin');
  expect(text).toContain("Shared with: ana@example.com, one of Blue Eel's experts");
  expect(text).toContain('Signature:');
});

test('an expert uploads the signed consent form, and only then opens the learner', async ({ page }) => {
  const actions: unknown[] = [];
  const signed = Buffer.from('%PDF-1.7 signed by the guardian');
  let held = [
    { id: 'g4', learner: 'l-robin', nickname: 'Robin', avatar: 'otter', kind: 'expert', scopes: ['progress', 'drawings'], expires_at: END, waiting_for_form: true },
  ];
  await page.goto('/');
  await mockExpert(page);
  await page.route(`${API}/grants`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    if (request.method() === 'POST') {
      const action = request.postDataJSON();
      actions.push(action);
      if (action.action === 'confirm_consent') held = [{ ...held[0], waiting_for_form: false, expires_at: 1804809600 }];
    }
    await route.fulfill(json(200, { notice: 7, waiting: [], given: [], held }));
  });
  await goToView(page, /Sign in/);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await goToView(page, /Learners shared with me/);
  const card = page.locator('.held-waiting-form');
  await expect(card).toContainText('A guardian wants to share Robin with you: progress and drawings.');
  await expect(page.getByRole('button', { name: 'Open Robin' })).toHaveCount(0);
  // A file that isn't a form is refused before it is sent.
  await card.getByLabel('Upload the signed consent form for Robin').setInputFiles({ name: 'notes.txt', mimeType: 'text/plain', buffer: Buffer.from('just words') });
  await expect(card.getByRole('alert')).toContainText('Upload the signed form as a PDF');
  await card.getByLabel('Upload the signed consent form for Robin').setInputFiles({ name: 'signed.pdf', mimeType: 'application/pdf', buffer: signed });
  await expect(page.getByRole('button', { name: 'Open Robin' })).toBeVisible();
  expect(actions).toEqual([{ action: 'confirm_consent', grant: 'g4', form: signed.toString('base64') }]);
});
