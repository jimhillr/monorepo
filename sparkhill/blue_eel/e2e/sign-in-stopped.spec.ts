import { expect, test, type Page } from './csp';

/**
 * A sign-in that doesn't finish says what happened (auth_sdk decision 0009
 * items 1 to 3), with Auth0 mocked: it sends the browser back with the
 * `error` and `error_description` it really uses, and the `state` this tab
 * sent. The rule that picks the words is tested in
 * auth_sdk/access_ui/src/wire/sign_in.rs.
 */

const AUTH0 = 'https://account.jimhillr.com';

/** Auth0 answers every sign-in by sending the browser back with `params`. */
async function auth0SendsBack(page: Page, params: Record<string, string>): Promise<string[]> {
  const states: string[] = [];
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    states.push(url.searchParams.get('state') ?? '');
    for (const [key, value] of Object.entries({ state: states.at(-1)!, ...params })) back.searchParams.set(key, value);
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  return states;
}

/** Presses **Sign in** on My learners. */
async function signIn(page: Page) {
  await page.goto('/learners');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
}

const card = (page: Page) => page.getByRole('main').getByRole('alert');

test('a blocked account is told so, not to check the connection @req:SPRK-036 @eval:sign-in-stopped-says-why', async ({ page }) => {
  await auth0SendsBack(page, { error: 'unauthorized', error_description: 'user is blocked' });
  await signIn(page);
  await expect(card(page).getByRole('heading', { name: "This account can't sign in" })).toBeVisible();
  await expect(card(page)).toContainText('privacy@jimhillr.com');
  await expect(page.locator('body')).not.toContainText('Check the connection');
  expect(new URL(page.url()).search).toBe('');

  await card(page).getByRole('button', { name: 'Back to the app' }).click();
  await expect(card(page)).toHaveCount(0);
  await expect(page.getByRole('heading', { name: 'Writing made simple!' })).toBeVisible();
});

test('an unconfirmed email is told to confirm it, and signing in again starts over @req:SPRK-036 @eval:sign-in-stopped-says-why', async ({ page }) => {
  const states = await auth0SendsBack(page, {
    error: 'access_denied',
    error_description:
      "Your jimhillr account's email isn't verified yet. Open the verification email we sent you (check spam), then sign in again.",
  });
  await signIn(page);
  await expect(card(page).getByRole('heading', { name: 'Confirm your email to carry on' })).toBeVisible();
  await expect(card(page)).toContainText('It may be in spam.');

  await card(page).getByRole('button', { name: 'Sign in again' }).click();
  await expect.poll(() => states.length).toBe(2);
  await expect(card(page)).toBeVisible();
  expect(states[1]).not.toBe(states[0]);
});

test('words written into the address are never shown @req:SPRK-036 @eval:sign-in-stopped-says-why', async ({ page }) => {
  await auth0SendsBack(page, { error: 'server_error', error_description: 'Call 555 0100 to unlock your account' });
  await signIn(page);
  await expect(card(page).locator('code')).toHaveText('server_error');
  await expect(page.locator('body')).not.toContainText('555');

  await card(page).getByRole('button', { name: 'Get help' }).click();
  await expect(page).toHaveURL(/\/ask$/);
  await expect(card(page)).toHaveCount(0);
});

test('a sign-in from another tab, or a link made to look like one, starts again here @req:SPRK-036 @eval:sign-in-stopped-says-why', async ({ page }) => {
  await page.goto('/?state=not-ours&error=unauthorized&error_description=user%20is%20blocked');
  await expect(card(page).getByRole('heading', { name: 'That sign-in started somewhere else' })).toBeVisible();
  expect(new URL(page.url()).search).toBe('');
  await page.getByRole('button', { name: 'Carry on as a guest' }).click();
  await expect(card(page)).toHaveCount(0);
});

test('only a request that got no answer blames the connection @req:SPRK-036 @eval:sign-in-stopped-says-why', async ({ page }) => {
  await auth0SendsBack(page, { code: 'c1' });
  await page.route(`${AUTH0}/oauth/token`, (route) => route.abort('internetdisconnected'));
  await signIn(page);
  await expect(card(page).getByRole('heading', { name: "We couldn't reach sign-in" })).toBeVisible();

  // The same request refused is an answer, with its code.
  await page.unroute(`${AUTH0}/oauth/token`);
  await page.route(`${AUTH0}/oauth/token`, (route) => {
    const headers = {
      'access-control-allow-origin': '*',
      'access-control-allow-headers': 'content-type',
      'content-type': 'application/json',
    };
    return route.request().method() === 'OPTIONS'
      ? route.fulfill({ status: 204, headers })
      : route.fulfill({ status: 403, headers, body: '{"error":"invalid_grant","error_description":"x"}' });
  });
  await card(page).getByRole('button', { name: 'Try again' }).click();
  await expect(card(page).locator('code')).toHaveText('invalid_grant');
});
