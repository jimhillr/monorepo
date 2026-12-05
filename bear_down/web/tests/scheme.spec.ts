import { test, expect } from '@playwright/test';

/**
 * The masthead's one-tap scheme button and the footer's Colours setting
 * change the same choice, so each shows what the other set.
 */
test('the masthead button and the Colours setting stay in step', async ({ page }) => {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/?arm=a');
  await expect(page.locator('li.game').first()).toBeVisible();
  const toggle = page.locator('button.scheme-toggle');
  const colours = page.getByLabel('Colours');
  await expect(colours).toHaveValue('system');
  await expect(toggle).toContainText('Dark');

  await toggle.click();
  await expect(page.locator('html')).toHaveAttribute('data-scheme', 'dark');
  await expect(colours).toHaveValue('dark');
  await expect(toggle).toContainText('Light');

  await colours.selectOption('light');
  await expect(page.locator('html')).toHaveAttribute('data-scheme', 'light');
  await expect(toggle).toContainText('Dark');
  await expect(toggle).toHaveAttribute('aria-label', 'Switch to dark mode');
});
