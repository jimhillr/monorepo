import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';

/**
 * When Auth0 can't be reached, the sign-in error doesn't push the sign-in
 * button off a phone's header: on a phone the message is the button's
 * tooltip and is still read out as a status (COOK-004).
 */
const AUTH0 = 'https://account.jimhillr.com/**';

test.describe('Account button with Auth0 unreachable', { tag: '@req:COOK-004' }, () => {
  for (const width of [320, 393]) {
    test.describe(`at ${width} px`, () => {
      test.use({ viewport: { width, height: 700 } });

      test('the header fits and the button keeps the message', async ({ page }) => {
        await page.route(AUTH0, (route) => route.abort());
        await page.goto('/');
        await pageReady(page);

        const header = page.locator('#header');
        await header.locator('.ds-account-sign-in').click();
        const error = header.locator('.ds-account-error');
        await expect(error).toHaveCount(1);
        const message = (await error.textContent())?.trim() ?? '';
        expect(message.length).toBeGreaterThan(0);

        const button = header.locator('.ds-account-sign-in');
        await expect(button).toBeVisible();
        await expect(button).toHaveAttribute('title', message);

        const box = await button.boundingBox();
        expect(box).not.toBeNull();
        expect(box!.x).toBeGreaterThanOrEqual(0);
        expect(box!.x + box!.width).toBeLessThanOrEqual(width);

        const overflow = await page.evaluate(
          () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
        );
        expect(overflow).toBeLessThanOrEqual(0);
      });
    });
  }
});
