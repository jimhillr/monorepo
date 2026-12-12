import { test, expect } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { pageReady } from './nav';

/**
 * When Auth0 can't be reached, the account button shows its error state: a
 * red avatar and a small "Sign in" cue. Both must stay readable against the
 * header in every theme and scheme (WCAG 1.4.3 and 1.4.11, COOK-005), so a
 * header's own button styles can't paint a background behind them.
 */
const AUTH0 = 'https://dev-jdadpn4pckxevrv5.us.auth0.com/**';

test.describe('Account button error state', { tag: '@req:COOK-005' }, () => {
  for (const scheme of ['light', 'dark'] as const) {
    test(`passes axe in the ${scheme} scheme`, async ({ page }) => {
      await page.emulateMedia({ colorScheme: scheme });
      await page.route(AUTH0, (route) => route.abort());
      await page.goto('/');
      await pageReady(page);

      const account = page.locator('#header .ds-account[data-state="error"]');
      await expect(account).toHaveCount(1);
      await expect(account.locator('.ds-account-cue')).toBeVisible();

      const results = await new AxeBuilder({ page })
        .include('#header .ds-account')
        .withTags(['wcag2a', 'wcag2aa'])
        .analyze();
      expect(results.violations).toEqual([]);
    });
  }
});
