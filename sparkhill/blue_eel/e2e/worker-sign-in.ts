import { type Page } from '@playwright/test';
import { goToView } from './settings-panel';
import { type ManageWorker } from './manage-worker';
import { type TestTenant } from './test-tenant';

/**
 * Signing in to Blue Eel against the real API Worker (manage-worker.ts),
 * for the tests that walk a grown-up's pages end to end
 * (guardian-worker.spec.ts, journey-guardian.spec.ts). Only Auth0's
 * sign-in page is played: it hands Blue Eel a code, and the code is
 * swapped for the stand-in tenant's real RS256 token for that adult
 * (test-tenant.ts), which the Worker checks as it checks Auth0's.
 */

const AUTH0 = 'https://account.jimhillr.com';
/** Where Blue Eel calls the Worker (API_ORIGIN in src/share.rs). */
const API_ORIGIN = 'https://api.blue-eel.jimhillr.com';
/** The API Blue Eel asks Auth0 for (AUDIENCE in src/learner_session.rs), as wrangler.toml's AUTH0_AUDIENCE. */
export const AUDIENCE = 'https://jimhillr-blue-eel-manage.pages.dev/api';

/**
 * Plays Auth0 for the synthetic adult `name` and sends every call for the
 * Worker to the local one, from the United States (the one country
 * ../../authz/consent.toml opens). Returns the token sent with
 * every call to the Worker, as its Authorization header.
 */
export async function connect(
  page: Page,
  tenant: TestTenant,
  worker: ManageWorker,
  name: string,
  origin: string,
): Promise<(string | undefined)[]> {
  const token = tenant.token(name, AUDIENCE);
  const cors = {
    'access-control-allow-origin': origin,
    'access-control-allow-headers': 'authorization, content-type',
    'access-control-allow-methods': 'GET, POST',
  };
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', 'code-1');
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: cors });
    await route.fulfill({
      status: 200,
      headers: { ...cors, 'content-type': 'application/json' },
      body: JSON.stringify({ access_token: token, token_type: 'Bearer', expires_in: 3600 }),
    });
  });
  const auth: (string | undefined)[] = [];
  await page.route(`${API_ORIGIN}/**`, async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    // The first question posts its token as the body (public/assets/first-answer.js).
    const posted = request.method() === 'POST' && url.pathname === '/api/me';
    const sent = posted ? `Bearer ${request.postData()}` : request.headers()['authorization'];
    if (request.method() !== 'OPTIONS') auth.push(sent);
    try {
      const response = await route.fetch({
        url: `${worker.origin}${url.pathname}${url.search}`,
        headers: { ...request.headers(), 'cf-ipcountry': 'US' },
      });
      await route.fulfill({ response });
    } catch (error) {
      // A page tells the Worker in the background that it was opened, so a
      // test can end, or close a page, with that call on its way.
      if (!/disposed|has been closed|Test ended/.test(String(error))) throw error;
    }
  });
  return auth;
}

/** Signs in from the left bar's Sign in: the Worker's roles decide where it lands. */
export async function signIn(page: Page) {
  await page.goto('/');
  await goToView(page, /Sign in/);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
}
