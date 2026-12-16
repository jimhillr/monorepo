import { expect, type Locator, type Page } from '@playwright/test';
import { goToView } from './settings-panel';

/**
 * An expert's sign-in with Auth0 and the experts' Worker mocked, as
 * guardian-mode.spec.ts mocks a guardian's: Blue Eel's own sign-in
 * (src/learner_session.rs, `Purpose::Expert`) swaps the code for a token
 * and an ID token, then asks `/api/me` what this adult may do
 * (src/experts.rs). Every other call to the Worker answers an empty list.
 */

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://manage.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};

/** The ID token's middle part for `claims`, base64url as Auth0 sends it. */
function idToken(claims: Record<string, unknown>): string {
  const part = (value: unknown) => Buffer.from(JSON.stringify(value)).toString('base64url');
  return `${part({ alg: 'RS256', typ: 'JWT' })}.${part(claims)}.signature`;
}

/** Mocks Auth0 and the Worker for an expert named Ana (`admin` for Blue Eel's admin). */
export async function mockExpert(page: Page, { admin = false } = {}): Promise<void> {
  const sub = admin ? 'auth0|owner' : 'auth0|expert';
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
      body: JSON.stringify({
        access_token: 'token-1',
        token_type: 'Bearer',
        expires_in: 3600,
        id_token: idToken({ sub, name: 'Ana', email: 'ana@example.com', email_verified: true }),
      }),
    });
  });
  await page.route(`${API}/**`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const path = new URL(route.request().url()).pathname;
    const body = path === '/api/me' ? { sub, tune: true, appoint: admin, waiting: 0 } : {};
    await route.fulfill({ status: 200, headers: { ...CORS, 'content-type': 'application/json' }, body: JSON.stringify(body) });
  });
}

/** Signs in as an expert from the left bar's Sign in, which opens the expert's first view. */
export async function signInAsExpert(page: Page, { admin = false } = {}): Promise<void> {
  await mockExpert(page, { admin });
  await goToView(page, /Sign in/);
  await page.getByRole('link', { name: 'Expert sign-in' }).click();
  await page.getByRole('button', { name: 'Sign in with jimhillr' }).click();
  await expect(page.locator('.actor-role')).toHaveText(admin ? 'Admin' : 'Expert');
}

/** The Practice lab (src/experts/lab.rs). */
export function labPage(page: Page): Locator {
  return page.getByRole('region', { name: 'Practice lab' });
}

/** Opens the Practice lab from the left bar and waits for its modes. */
export async function openLab(page: Page): Promise<Locator> {
  await goToView(page, /Practice lab/);
  const lab = labPage(page);
  await expect(lab.getByRole('group', { name: 'For domain experts' })).toBeVisible();
  return lab;
}
