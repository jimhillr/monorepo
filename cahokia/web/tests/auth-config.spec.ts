import { expect } from '@playwright/test';
import { test } from './app';

/**
 * Guards for the Auth0 sign-in config (cahokia/docs/plans/2026-11-prod-oidc-error.md).
 *
 * Pressing Sign in asks the real Auth0 tenant how to sign in there, so a broken
 * issuer, client or CSP fails CI instead of showing up on the live site.
 */

const AUTH0_AUTHORIZE = 'https://account.jimhillr.com/authorize**';

const SIGN_IN = 'Sign in with jimhillr';

test.describe('Auth0 sign-in config @req:CAHO-003 @network', { tag: '@smoke' }, () => {
  // AUTH-003: the home page must never show a sign-in error.
  test('home page shows Sign in with jimhillr, never a sign-in error', async ({ page }) => {
    await page.goto('/');

    await expect(page.locator('.ds-account-error')).toHaveCount(0);
    await expect(page.getByRole('button', { name: SIGN_IN })).toBeEnabled();
    // The hint is the avatar's tooltip; on screen only a small "Sign in" shows.
    await expect(page.locator('#navbar .ds-account-sign-in')).toHaveAttribute(
      'title',
      'One jimhillr account works in every jimhillr app.',
    );
    await expect(page.locator('#navbar .ds-account-cue')).toHaveText('Sign in');
  });

  // AUTH-002: the redirect URI is the site root from every page, so it
  // matches Auth0's Allowed Callback URLs exactly.
  test('login from another page sends the site root as redirect_uri', async ({
    page,
    baseURL,
  }) => {
    let authorizeUrl: URL | undefined;
    await page.route(AUTH0_AUTHORIZE, async (route) => {
      authorizeUrl = new URL(route.request().url());
      await route.fulfill({ status: 200, contentType: 'text/html', body: 'stub' });
    });

    await page.goto('/history?tab=timeline');
    await page.getByRole('button', { name: SIGN_IN }).click();

    await expect.poll(() => authorizeUrl?.toString(), { timeout: 30_000 }).toBeTruthy();
    const origin = new URL(baseURL ?? 'http://localhost:8080').origin;
    expect(authorizeUrl?.searchParams.get('redirect_uri')).toBe(`${origin}/`);
  });
});
