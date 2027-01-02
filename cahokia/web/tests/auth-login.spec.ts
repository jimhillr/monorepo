import { expect, type Page } from '@playwright/test';
import { test } from './app';
import { pretendAuth0 } from './pretend-auth0';

/**
 * Only someone who signs in needs Auth0 (src/account.rs), so a visit asks it
 * nothing: no second host to reach on every page, and no error when it is
 * down. Auth0 is a pretend one here (`pretend-auth0.ts`);
 * auth-config.spec.ts asks the real one.
 */

const HOST = 'account.jimhillr.com';
const NAME = 'Pat Tester';

const signInButton = (page: Page) =>
  page.locator('#navbar').getByRole('button', { name: 'Sign in with jimhillr' });

test('a visit asks Auth0 nothing until someone signs in', { tag: '@req:CAHO-003' }, async ({
  page,
}) => {
  const asked: string[] = [];
  page.on('request', (request) => {
    const url = new URL(request.url());
    if (url.hostname === HOST) asked.push(url.pathname);
  });
  await pretendAuth0(page, 'test|pat', NAME);

  await page.goto('/family-tree');
  await expect(page.locator('svg.family-tree')).toBeVisible();
  // The button works from the first moment, with nothing to wait for.
  await expect(signInButton(page)).toBeEnabled();
  await page.waitForLoadState('networkidle');
  expect(asked).toEqual([]);

  await signInButton(page).click();
  await expect(page.getByLabel(`Account: ${NAME}`)).toBeVisible();
  expect(asked).toContain('/.well-known/openid-configuration');
});

test('when Auth0 is down, the button says so and pressing it again tries again', async ({
  page,
}) => {
  await page.route(`https://${HOST}/**`, (route) => route.abort());
  await page.goto('/about');
  await expect(page.locator('.ds-account-error')).toHaveCount(0);

  await signInButton(page).click();
  const error = page.locator('#navbar .ds-account-error');
  await expect(error).toHaveCount(1);
  // A short message for people, with no technical detail.
  const words = (await error.textContent()) ?? '';
  expect(words.length).toBeLessThan(60);
  expect(words).not.toMatch(/https?:|oidc|discovery/i);

  await page.unroute(`https://${HOST}/**`);
  await pretendAuth0(page, 'test|pat', NAME);
  await signInButton(page).click();
  await expect(page.getByLabel(`Account: ${NAME}`)).toBeVisible();
  await expect(page).toHaveURL(/\/about$/);
});
