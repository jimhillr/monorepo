import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';
import { pretendAuth0 } from './pretend-auth0';

/**
 * Only someone who signs in needs Auth0 (src/auth.rs), so a visit asks it
 * nothing: no second host to look up in the first second of every page, and
 * no error when it is down.
 */

const HOST = 'account.jimhillr.com';
const SIGN_IN = 'Sign in with jimhillr';

test('a visit asks Auth0 nothing until someone signs in', { tag: '@req:COOK-004' }, async ({ page }) => {
  test.skip(!!process.env.BASE_URL, 'the pretend Auth0 is for the debug build');
  const asked: string[] = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (url.hostname === HOST) asked.push(url.pathname);
  });
  await pretendAuth0(page, 'auth0|pat', 'Pat Reader');
  await page.goto('/recipe/1');
  await pageReady(page);
  expect(asked).toEqual([]);

  await page.locator('#header').getByRole('button', { name: SIGN_IN }).click();
  await expect(page.getByLabel('Account: Pat Reader')).toBeVisible();
  // And back on the page they signed in from.
  await expect(page).toHaveURL(/\/recipe\/1$/);
});

test('when Auth0 is down, pressing Sign in again tries again', async ({ page }) => {
  test.skip(!!process.env.BASE_URL, 'the pretend Auth0 is for the debug build');
  await page.route(`https://${HOST}/**`, (route) => route.abort());
  await page.goto('/');
  await pageReady(page);
  const button = page.locator('#header').getByRole('button', { name: SIGN_IN });
  await button.click();
  await expect(page.locator('#header .ds-account')).toHaveAttribute('data-state', 'error');

  await page.unroute(`https://${HOST}/**`);
  await pretendAuth0(page, 'auth0|pat', 'Pat Reader');
  await button.click();
  await expect(page.getByLabel('Account: Pat Reader')).toBeVisible();
});
