import { expect, test } from '@playwright/test';

/**
 * An address the app has no page for, such as a mistyped or old link,
 * shows the live app's wrong-page screen instead of a blank page, and
 * "Go back" goes home (src/pages/not_found.rs).
 */
test('an unknown address shows the wrong-page screen @smoke', async ({ page }) => {
  await page.goto('/no-such-page');
  await expect(page.getByText('Sorry, you appear to have turned to the wrong page...')).toBeVisible();
  await expect(page.getByText('(404)')).toBeVisible();
  await expect(page.getByRole('img', { name: 'Sad face' })).toBeVisible();

  await page.getByRole('link', { name: 'Go back' }).click();
  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole('link', { name: 'Begin' })).toBeVisible();
});

test('the practice menu shows the version', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Menu' }).click();
  const footer = page.locator('.menu-footer');
  await expect(footer).toContainText(/^v\d+\.\d+\.\d+/);
  await expect(footer).toContainText('© 2020');
});
