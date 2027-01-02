import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';
import { pretendAuth0 } from './pretend-auth0';

/**
 * The browser build refuses an ID token that isn't meant for this sign-in.
 * auth_sdk's own tests (src/id_token/tests.rs) cover every check; these show
 * that the checks also run in the browser, with its clock.
 */

const NAME = 'Pat Impostor';
const HOUR_AGO = Math.floor(Date.now() / 1000) - 3600;

const refused: { what: string; claims?: object; forged?: boolean }[] = [
  { what: "signed with a stranger's key", forged: true },
  { what: 'from another sign-in', claims: { nonce: 'another-sign-in' } },
  { what: 'that has expired', claims: { exp: HOUR_AGO } },
  { what: 'for another app', claims: { aud: 'another-app' } },
  { what: 'from another issuer', claims: { iss: 'https://evil.example/' } },
];

test.describe('Refused sign-ins', () => {
  test.skip(!!process.env.BASE_URL, 'the pretend Auth0 is for the debug build');

  for (const { what, claims = {}, forged = false } of refused) {
    test(`an ID token ${what} signs nobody in`, async ({ page }) => {
      const tenant = await pretendAuth0(page, 'auth0|impostor', NAME);
      Object.assign(tenant, { claims, forged });
      await page.goto('/curators');
      await pageReady(page);
      await page.locator('#content').getByRole('button', { name: 'Sign in with jimhillr' }).click();

      await expect(page.locator('#header .ds-account')).toContainText('Sign-in verification failed');
      await expect(page.getByLabel(`Account: ${NAME}`)).toHaveCount(0);
    });
  }
});
