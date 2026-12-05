import { test, expect } from '@playwright/test';

/**
 * The masthead's one-tap scheme button is the page's only colour control
 * (the footer's Appearance picker is gone, Jim 2026-12-05): it flips the
 * scheme, says what the next tap does, and the browser remembers it.
 */
test('the masthead button flips light and dark and is remembered', async ({ page }) => {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/?arm=a');
  await expect(page.locator('li.game').first()).toBeVisible();
  const toggle = page.locator('button.scheme-toggle');
  await expect(toggle).toContainText('Dark');

  await toggle.click();
  await expect(page.locator('html')).toHaveAttribute('data-scheme', 'dark');
  await expect(toggle).toContainText('Light');
  await expect(toggle).toHaveAttribute('aria-label', 'Switch to light mode');

  await page.reload();
  await expect(page.locator('html')).toHaveAttribute('data-scheme', 'dark');
  await expect(toggle).toContainText('Light');

  await toggle.click();
  await expect(page.locator('html')).toHaveAttribute('data-scheme', 'light');
  await expect(toggle).toHaveAttribute('aria-label', 'Switch to dark mode');
});
