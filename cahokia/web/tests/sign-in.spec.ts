import { expect } from '@playwright/test';
import { test } from './app';
import { pretendAuth0 } from './pretend-auth0';

/**
 * Signing in and out, all the way through, with a pretend Auth0
 * (`pretend-auth0.ts`), at the phone and computer sizes of
 * playwright.config.ts.
 */

const NAME = 'Pat Tester';

test('signing in finishes on the page it started from, and Sign out can be pressed @req:CAHO-003', async ({
  page,
  baseURL,
}) => {
  const tenant = await pretendAuth0(page, 'test|pat', NAME);
  const navbar = page.locator('#navbar');

  await page.goto('/about');
  await navbar.getByRole('button', { name: 'Sign in with jimhillr' }).click();

  // The router rewrites `/?code=...` to `/` as the app starts, so the app
  // must have read the code before that.
  const account = navbar.getByLabel(`Account: ${NAME}`);
  await expect(account).toBeVisible();
  await expect(page).toHaveURL(/\/about$/);

  await account.click();
  const panel = navbar.locator('.ds-account-panel');
  await expect(panel).toContainText(NAME);
  // The whole menu is on the screen, not cut off at a side.
  await expect(panel).toBeInViewport({ ratio: 1 });

  await panel.getByRole('button', { name: 'Sign out' }).click();
  await expect.poll(() => tenant.signOuts).toHaveLength(1);
  const back = new URL(tenant.signOuts[0] ?? '');
  expect(back.origin).toBe(new URL(baseURL ?? 'http://localhost:8080').origin);
  expect(back.pathname).toBe('/');
});

/**
 * The browser build refuses an ID token that isn't meant for this sign-in.
 * auth_sdk's own tests (src/id_token/tests.rs) cover every check; these show
 * that the checks also run in the browser, with its clock.
 */
const HOUR_AGO = Math.floor(Date.now() / 1000) - 3600;

const refused: { what: string; claims?: object; forged?: boolean }[] = [
  { what: "signed with a stranger's key", forged: true },
  { what: 'from another sign-in', claims: { nonce: 'another-sign-in' } },
  { what: 'that has expired', claims: { exp: HOUR_AGO } },
  { what: 'for another app', claims: { aud: 'another-app' } },
  { what: 'from another issuer', claims: { iss: 'https://evil.example/' } },
];

for (const { what, claims = {}, forged = false } of refused) {
  test(`an ID token ${what} signs nobody in`, async ({ page }) => {
    const tenant = await pretendAuth0(page, 'test|impostor', NAME);
    Object.assign(tenant, { claims, forged });
    const navbar = page.locator('#navbar');

    await page.goto('/about');
    await navbar.getByRole('button', { name: 'Sign in with jimhillr' }).click();

    await expect(navbar).toContainText('Sign-in verification failed');
    await expect(navbar.getByLabel(`Account: ${NAME}`)).toHaveCount(0);
  });
}
