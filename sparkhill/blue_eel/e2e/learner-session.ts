import { mockAccount } from './account';
import { expect, type Page } from './csp';

/**
 * A guardian's timed learner session with Auth0 and the API Worker mocked,
 * for the specs that look at one (learner-session.spec.ts, axe.spec.ts).
 */

export const AUTH0 = 'https://account.jimhillr.com';
export const WORKER = 'https://api.blue-eel.jimhillr.com/api/learner/session';
export const START = new Date('2026-12-14T16:00:00Z');
/** The mocks answer only this page's own origin, as Auth0 and the Worker do. */
export const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
export const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};

/** What the mocks saw. */
export interface Seen {
  authorize: URL[];
  worker: { method: string; body: string | null; auth: string | null }[];
  logouts: number;
}

export async function mock(page: Page, guardianOf = ['l-robin'], shares = false, robin = 'Robin'): Promise<Seen> {
  const seen: Seen = { authorize: [], worker: [], logouts: 0 };
  await page.clock.install({ time: START });
  await page.addInitScript(() => localStorage.setItem('blueeel.dev.guardian', 'on'));
  await mockAccount(page, { roles: () => ['guardian'] });

  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    seen.authorize.push(url);
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', `code-${seen.authorize.length}`);
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const sent = route.request().postDataJSON();
    expect(sent.grant_type).toBe('authorization_code');
    expect(sent.code_verifier).toMatch(/^[A-Za-z0-9_-]{43}$/);
    await route.fulfill({
      status: 200,
      headers: { ...CORS, 'content-type': 'application/json' },
      body: JSON.stringify({ access_token: `token-${sent.code}`, token_type: 'Bearer', expires_in: 3600 }),
    });
  });
  await page.route(`${AUTH0}/oidc/logout**`, async (route) => {
    seen.logouts += 1;
    const back = new URL(route.request().url()).searchParams.get('post_logout_redirect_uri') ?? '/';
    await route.fulfill({ status: 302, headers: { location: `${back}/` } });
  });
  await page.route(WORKER, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    seen.worker.push({ method: request.method(), body: request.postData(), auth: request.headers()['authorization'] ?? null });
    const json = (status: number, body: unknown) =>
      route.fulfill({ status, headers: { ...CORS, 'content-type': 'application/json' }, body: JSON.stringify(body) });
    if (request.method() === 'GET') {
      const all = [
        { id: 'l-robin', nickname: robin, avatar: 'otter' },
        { id: 'l-sky', nickname: 'Sky', avatar: 'owl' },
      ];
      return json(200, { learners: all.filter((l) => guardianOf.includes(l.id)), lengths: [15, 30, 45, 60], running: [] });
    }
    const action = request.postDataJSON();
    if (action.action === 'start') {
      const now = Math.floor((await page.evaluate(() => Date.now())) / 1000);
      return json(200, { learner: action.learner, ends_at: now + action.minutes * 60, shares });
    }
    return json(200, { learner: action.learner, ended: true });
  });
  return seen;
}

/**
 * Signs a guardian in from Start a session, which the sign-in comes back to
 * (sparkhill decision 0008 item 9), and starts `learner`'s session on the
 * letters, or on `practice`.
 */
export async function startSession(
  page: Page,
  minutes: string,
  learner = 'Robin',
  practice?: { sequence: string; technique: string },
) {
  await page.goto('/session');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  const form = page.getByRole('region', { name: 'Start a session' });
  await expect(form.getByRole('button', { name: 'Start', exact: true })).toBeVisible();
  await form.getByRole('radio', { name: learner, exact: true }).check();
  await form.getByRole('radio', { name: `${minutes} minutes` }).check();
  if (practice) {
    await form.getByRole('textbox', { name: 'Sequence' }).fill(practice.sequence);
    await form.getByRole('combobox', { name: 'Technique' }).selectOption(practice.technique);
  }
  await form.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(form).toBeHidden();
}
