import { expect, test, type Page } from './csp';

/**
 * What only the built site can get wrong. `dx serve` and the Rust tests run
 * a different build from the one people use, so on 2026-12-22 a release-only
 * step (`dx bundle --wasm-split`) blanked the sign-in address while every
 * test passed: Auth0 got `/authorize?&&&&` and answered with an error page.
 * The `@smoke` tests run after each deploy against the live site (BASE_URL).
 */
const AUTH0 = 'https://account.jimhillr.com';

async function startSignIn(page: Page) {
  await page.goto('/sign-in');
  await page.locator('#main').getByRole('button', { name: 'Sign in or create an account' }).click();
}

test('sign-in asks Auth0 for everything it needs @smoke @req:SPRK-017 @eval:sign-in-asks-auth0-in-full', async ({ page, baseURL }) => {
  let asked: URL | undefined;
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    asked = new URL(route.request().url());
    await route.fulfill({ status: 200, contentType: 'text/html', body: 'Auth0' });
  });
  await startSignIn(page);
  await expect.poll(() => asked?.href).toBeTruthy();
  const query = Object.fromEntries(asked!.searchParams);
  expect(query).toEqual({
    response_type: 'code',
    client_id: 'n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE', // CLIENT_ID in src/learner_session.rs
    redirect_uri: `${new URL(baseURL ?? 'http://localhost:8080').origin}/`,
    audience: 'https://jimhillr-blue-eel-manage.pages.dev/api',
    scope: 'openid',
    code_challenge_method: 'S256',
    prompt: 'login',
    max_age: '0',
    state: expect.stringMatching(/.+/),
    nonce: expect.stringMatching(/.+/),
    code_challenge: expect.stringMatching(/.+/),
  });
});

test("sign-in opens Auth0's login page, not an error @smoke @req:SPRK-017 @eval:sign-in-reaches-the-login-page", async ({ page }) => {
  test.skip(!process.env.BASE_URL, "Auth0 sends people back only to the live site, so it refuses a local one");
  await startSignIn(page);
  // Auth0 checks the application, callback and API before it shows this
  // page; anything wrong stays on /authorize or goes to an error page.
  await expect(page).toHaveURL(new RegExp(`^${AUTH0}/u/login`), { timeout: 20_000 });
  await expect(page.getByRole('textbox', { name: /email/i })).toBeVisible();
});

test("an experts' page draws @smoke", async ({ page }) => {
  await page.goto('/experts');
  await expect(page.getByRole('heading', { name: 'Experts', level: 1 })).toBeVisible();
  await expect(page.locator('#main').getByRole('button', { name: 'Sign in' })).toBeVisible();
});
