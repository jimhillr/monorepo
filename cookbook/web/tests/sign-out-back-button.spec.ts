import { createSign, generateKeyPairSync } from 'node:crypto';
import { expect, type Page } from '@playwright/test';
import { test } from './app';

/**
 * After Sign out, the browser's Back button never shows the last person
 * signed in again (auth_sdk's `page_cache`, used by every app that signs in
 * through `WebAuthProvider`).
 *
 * Auth0 is played by the test, so these need no network and no account.
 */

const AUTH0 = 'https://account.jimhillr.com';
const CLIENT_ID = 'savzmZnyHcvewGkQX8aaInwPFonC9k2x';
const NAME = 'Pat Tester';

const { publicKey, privateKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });

/** An ID token signed with this run's throwaway key. */
function idToken(nonce: string): string {
  const part = (value: object) => Buffer.from(JSON.stringify(value)).toString('base64url');
  const now = Math.floor(Date.now() / 1000);
  const claims = {
    iss: `${AUTH0}/`,
    aud: CLIENT_ID,
    sub: 'test|pat',
    name: NAME,
    nonce,
    iat: now,
    exp: now + 3600,
  };
  const signed = `${part({ alg: 'RS256', kid: 'test', typ: 'JWT' })}.${part(claims)}`;
  return `${signed}.${createSign('RSA-SHA256').update(signed).sign(privateKey, 'base64url')}`;
}

/** Plays Auth0: discovery, keys, the sign-in page, the token and the logout. */
async function mockAuth0(page: Page) {
  const auth0 = { state: '', nonce: '', logouts: 0, discovery: Promise.resolve() };
  await page.route(`${AUTH0}/**`, async (route) => {
    const url = new URL(route.request().url());
    const headers = {
      'access-control-allow-origin': route.request().headers()['origin'] ?? '',
      'access-control-allow-headers': '*',
    };
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers });
    switch (url.pathname) {
      case '/.well-known/openid-configuration':
        await auth0.discovery;
        return route.fulfill({
          headers,
          json: {
            issuer: `${AUTH0}/`,
            authorization_endpoint: `${AUTH0}/authorize`,
            token_endpoint: `${AUTH0}/oauth/token`,
            jwks_uri: `${AUTH0}/.well-known/jwks.json`,
            response_types_supported: ['code'],
            subject_types_supported: ['public'],
            id_token_signing_alg_values_supported: ['RS256'],
          },
        });
      case '/.well-known/jwks.json':
        return route.fulfill({
          headers,
          json: {
            keys: [{ ...publicKey.export({ format: 'jwk' }), kid: 'test', alg: 'RS256', use: 'sig' }],
          },
        });
      case '/authorize':
        auth0.state = url.searchParams.get('state') ?? '';
        auth0.nonce = url.searchParams.get('nonce') ?? '';
        return route.fulfill({ contentType: 'text/html', body: 'Auth0 sign-in' });
      case '/oauth/token':
        return route.fulfill({
          headers,
          json: {
            access_token: 'test-access-token',
            token_type: 'Bearer',
            expires_in: 3600,
            id_token: idToken(auth0.nonce),
          },
        });
      case '/oidc/logout':
        auth0.logouts += 1;
        // No page to go to, so the signed-out one stays to be looked at.
        return route.fulfill({ status: 204 });
      default:
        return route.fulfill({ status: 404, headers });
    }
  });
  return auth0;
}

const signInButton = (page: Page) =>
  page.locator('#header').getByRole('button', { name: 'Sign in with jimhillr' });

const account = (page: Page) => page.locator('#header').getByLabel(`Account: ${NAME}`);

/** Signs in through the mock and waits for the name in the header. */
async function signIn(page: Page) {
  const auth0 = await mockAuth0(page);
  await page.goto('/');
  await signInButton(page).click();
  await expect.poll(() => auth0.state).not.toBe('');
  await page.waitForURL(`${AUTH0}/authorize**`);

  // The router can take the answer out of the address before auth_sdk has
  // read it, so hold discovery, put it back, then let the sign-in go on.
  let goOn = () => {};
  auth0.discovery = new Promise((resolve) => {
    goOn = resolve;
  });
  const answer = `/?code=test-code&state=${encodeURIComponent(auth0.state)}`;
  await page.goto(answer);
  await expect(signInButton(page)).toBeAttached();
  await page.evaluate((url) => history.replaceState(history.state, '', url), answer);
  goOn();
  await expect(account(page)).toBeVisible();
  return auth0;
}

test('the Back button after signing out never shows the last person signed in', async ({ page }) => {
  const auth0 = await signIn(page);
  await account(page).click();
  await page.locator('#header').getByRole('button', { name: 'Sign out' }).click();
  await expect.poll(() => auth0.logouts).toBe(1);

  // Playwright turns the browser's own page cache off, so send the events
  // it sends: the page is put away, then Back brings it out of memory.
  await page.evaluate(() => {
    dispatchEvent(new PageTransitionEvent('pagehide', { persisted: true }));
  });
  await expect(page.locator('body')).toBeHidden();
  await page.evaluate(() => {
    dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }));
  });
  await expect(signInButton(page)).toBeVisible();
  await expect(account(page)).toHaveCount(0);
});
