import { expect, test } from '@playwright/test';
import { openLeftBar } from './settings-panel';

/**
 * An address the app has no page for, such as a mistyped or old link,
 * shows the live app's wrong-page screen instead of a blank page, and
 * "Go back" goes home (src/pages/not_found.rs). On a release build the
 * site answers it with a real 404 (WEB-106, the 404.html that
 * ../blue_eel_cloudflare's release adds); `dx serve` answers every path
 * with 200, so only a run against a deployed site checks the status.
 */
test('an unknown address shows the wrong-page screen @smoke @req:SPRK-014 @eval:wrong-page-screen', async ({ page }) => {
  const response = await page.goto('/no-such-page');
  if (process.env.BASE_URL) {
    expect(response?.status()).toBe(404);
  }
  await expect(page.getByText('Sorry, you appear to have turned to the wrong page...')).toBeVisible();
  await expect(page.getByText('(404)')).toBeVisible();
  await expect(page.getByRole('img', { name: 'Sad face' })).toBeVisible();

  await page.getByRole('link', { name: 'Go back' }).click();
  await expect(page).toHaveURL(/\/$/);
  await expect(page.getByRole('link', { name: 'Begin' })).toBeVisible();
});

test('the left bar shows the version @smoke @req:SPRK-014 @eval:menu-shows-the-version', async ({ page }) => {
  await page.goto('/');
  // A drawer behind the menu button on a phone, a rail on a wide screen.
  await openLeftBar(page);
  const footer = page.locator('.menu-footer:visible');
  await expect(footer).toContainText(/^v\d+\.\d+\.\d+/);
  await expect(footer).toContainText('© 2020');
});

test('every page of the app loads with 200 @smoke', async ({ request }) => {
  for (const path of ['/', '/letter', '/word', '/capital', '/congratulations', '/settings', '/letter?practice=b']) {
    const response = await request.get(path);
    expect(response.status(), path).toBe(200);
  }
});
