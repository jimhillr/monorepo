import { expect, test, type Page } from './csp';
import { mockAccount } from './account';

/**
 * The one invitation page, /join (src/pages/join.rs, sparkhill decision
 * 0008 item 8), with Auth0 and the API Worker mocked: a link carries the
 * code in its fragment, the page says what kind of invitation it is
 * before sign-in (from the learner notice, naming no one), the one
 * sign-in comes back to it, a new account answers the adult question
 * there, and Accept joins as a second guardian.
 */

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://api.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};
const CODE = 'K7M2QX9PWR';
const DAY = 24 * 60 * 60;

interface Seen {
  joins: { code: string; auth: string | null }[];
  actions: unknown[];
}

async function mock(page: Page): Promise<Seen> {
  const seen: Seen = { joins: [], actions: [] };
  let guardian = false;
  let joined = false;
  await page.addInitScript(() => localStorage.setItem('blueeel.dev.guardian', 'on'));
  await mockAccount(page, { roles: () => (guardian ? ['guardian'] : []) });
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', 'code-1');
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill({
      status: 200,
      headers: { ...CORS, 'content-type': 'application/json' },
      body: JSON.stringify({ access_token: 'token-1', token_type: 'Bearer', expires_in: 3600 }),
    });
  });
  const json = (status: number, body: unknown) => ({
    status,
    headers: { ...CORS, 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  await page.route(`${API}/join`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const { code } = request.postDataJSON();
    seen.joins.push({ code, auth: request.headers()['authorization'] ?? null });
    if (code.replace(/[-\s]/g, '').toUpperCase() !== CODE) {
      return route.fulfill(json(404, { error: "that code isn't right or has expired" }));
    }
    const now = Math.floor(Date.now() / 1000);
    await route.fulfill(json(200, { kind: 'second_guardian', expires_at: now + 14 * DAY - 60 }));
  });
  await page.route(`${API}/learner/session`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(json(200, { learners: [], lengths: [15, 30, 45, 60], running: [] }));
  });
  await page.route(`${API}/guardian`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    if (request.method() === 'POST') {
      const action = request.postDataJSON();
      seen.actions.push(action);
      if (action.action === 'confirm_adult') guardian = true;
      if (action.action === 'accept_invite') joined = true;
    }
    await route.fulfill(
      json(200, {
        open: true,
        notice: 3,
        notice_items: [{ level: 0, says: 'For each learner you add: a nickname, the picture they tap to start.' }],
        adult: guardian ? { guardian: true, educator: false, confirmed_at: 1797033600 } : null,
        learners: joined ? [{ id: 'l-1', nickname: 'Robin', avatar: 'otter', consent_level: 0, guardians: 2 }] : [],
      }),
    );
  });
  return seen;
}

test('a link opens the invitation, names no one, and a new account accepts it after signing in', async ({ page }) => {
  const seen = await mock(page);
  await page.goto(`/join#code=${CODE}`);
  const card = page.getByRole('article', { name: 'Join as a second guardian' });
  await expect(card).toContainText('If you accept');
  await expect(card).toContainText('Never shared');
  await expect(card).toContainText('It ends by itself in 14 days.');
  // Before sign-in: no learner, no name, no email.
  await expect(page.getByRole('main')).not.toContainText('Robin');
  await expect(page.getByRole('main')).not.toContainText('@');
  // The code left the address bar, and the Worker was asked with no token.
  expect(new URL(page.url()).hash).toBe('');
  expect(seen.joins).toEqual([{ code: CODE, auth: null }]);

  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  // Back on the invitation, not the welcome page (decision 0008 item 4).
  await expect(page).toHaveURL(/\/join$/);
  await expect(card).toBeVisible();
  await page.getByLabel('What year were you born?').fill('1979');
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByRole('button', { name: 'Accept' }).click();
  await expect(page).toHaveURL(/\/learners$/);
  expect(seen.actions).toEqual([
    { action: 'confirm_adult', role: 'guardian', birth_year: 1979, notice: 3 },
    { action: 'accept_invite', code: CODE },
  ]);
  // The code is forgotten once answered, and no token reached storage.
  const stored = await page.evaluate(() => JSON.stringify({ ...localStorage }) + JSON.stringify({ ...sessionStorage }));
  expect(stored).not.toContain(CODE);
  expect(stored).not.toContain('token-1');
});

test('a typed code opens the invitation, and a wrong one says so', async ({ page }) => {
  const seen = await mock(page);
  await page.goto('/join');
  const field = page.getByLabel('The code you were given');
  await field.fill('aaaa-aaaa-aa');
  await page.getByRole('button', { name: 'Open the invitation' }).click();
  await expect(page.getByRole('main').getByRole('alert')).toContainText("That code isn't right or has expired.");
  await field.fill('k7m2-qx9p-wr');
  await page.getByRole('button', { name: 'Open the invitation' }).click();
  await expect(page.getByRole('article', { name: 'Join as a second guardian' })).toBeVisible();
  expect(seen.joins.map((j) => j.code)).toEqual(['AAAAAAAAAA', CODE]);
});

test('declining shares nothing and forgets the code', async ({ page }) => {
  const seen = await mock(page);
  await page.goto(`/join#code=${CODE}`);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page).toHaveURL(/\/join$/);
  await page.getByLabel('What year were you born?').fill('1979');
  await page.getByRole('button', { name: 'Continue' }).click();
  await page.getByRole('button', { name: 'Decline' }).click();
  await expect(page.getByRole('main')).toContainText('You declined. Nothing was shared');
  expect(seen.actions.some((a) => (a as { action: string }).action === 'accept_invite')).toBe(false);
  const stored = await page.evaluate(() => JSON.stringify({ ...sessionStorage }));
  expect(stored).not.toContain(CODE);
});
