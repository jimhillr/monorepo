import { test, expect } from '@playwright/test';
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
