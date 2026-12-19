import { expect, test, type Page } from '@playwright/test';
import { goToView } from './settings-panel';

/**
 * Guardian mode's My learners (src/guardian_mode.rs, sparkhill decision 0006
 * item 13, standards decision 0044) with Auth0 and the management Worker
 * mocked: a newcomer signs in to Blue Eel itself, answers the adult question,
 * adds a learner, and goes back to the picker, where the learner is ready to
 * tap. No management app is involved.
 *
 * It ships off with the learner session; debug builds turn it on with a
 * localStorage key that release builds never read.
 */

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://manage.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};
const NOTICE = [
  { level: 0, says: 'For each learner you add: a nickname, the picture they tap to start.' },
  { level: 2, says: 'While a learner shares: the newest 3 drawings of each letter or word.' },
];

interface Learner {
  id: string;
  nickname: string;
  avatar: string;
}

async function mock(page: Page): Promise<{ actions: unknown[]; auth: (string | null)[] }> {
  const seen = { actions: [] as unknown[], auth: [] as (string | null)[] };
  const learners: Learner[] = [];
  let adult: { guardian: boolean; educator: boolean; confirmed_at: number } | null = null;
  await page.addInitScript(() => localStorage.setItem('blueeel.dev.guardian', 'on'));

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
  await page.route(`${API}/learner/session`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(json(200, { learners, lengths: [15, 30, 45, 60], running: [] }));
  });
  await page.route(`${API}/guardian`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    seen.auth.push(request.headers()['authorization'] ?? null);
    if (request.method() === 'POST') {
      const action = request.postDataJSON();
      seen.actions.push(action);
      if (action.action === 'confirm_adult') adult = { guardian: true, educator: false, confirmed_at: 1797033600 };
      if (action.action === 'add_learner') {
        learners.push({ id: `l-${learners.length}`, nickname: action.nickname, avatar: action.avatar });
      }
    }
    await route.fulfill(
      json(200, {
        open: true,
        notice: 3,
        notice_items: NOTICE,
        adult,
        learners: learners.map((l) => ({ ...l, consent_level: 0, guardians: 1 })),
      }),
    );
  });
  return seen;
}

test('a guardian adds a learner in Blue Eel and starts their session there', async ({ page }) => {
  const seen = await mock(page);
  await page.goto('/');
  await goToView(page, /Sign in/);
  await page.getByRole('button', { name: 'Guardian sign-in' }).click();
  // Signing in opens Start a session (sparkhill decision 0007 item 4).
  const start = page.getByRole('region', { name: 'Start a session' });
  await expect(start).toContainText('Add them under My learners');

  await goToView(page, /My learners/);
  const view = page.getByRole('region', { name: 'My learners' });
  await expect(view).toContainText('Before you start');
  await expect(view).toContainText('For each learner you add');
  await view.getByLabel('What year were you born?').fill('1980');
  await view.getByRole('button', { name: 'Continue' }).click();

  await view.getByLabel('Nickname').fill('Robin');
  await view.getByLabel(/Otter/).check();
  await view.getByRole('button', { name: 'Add learner' }).click();
  await expect(view.getByRole('img', { name: 'Otter' })).toBeVisible();
  expect(seen.actions).toEqual([
    { action: 'confirm_adult', role: 'guardian', birth_year: 1980, notice: 3 },
    { action: 'add_learner', nickname: 'Robin', avatar: 'otter' },
  ]);
  // Every call carries the guardian's token, which never reaches storage.
  expect(seen.auth.every((a) => a === 'Bearer token-1')).toBe(true);
  const stored = await page.evaluate(() => JSON.stringify({ ...localStorage }) + JSON.stringify({ ...sessionStorage }));
  expect(stored).not.toContain('token-1');

  await goToView(page, /Start a session/);
  await expect(start.getByRole('radio', { name: 'Robin', exact: true })).toBeVisible();
});
