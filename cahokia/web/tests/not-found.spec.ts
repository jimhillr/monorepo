import { expect } from '@playwright/test';
import { test } from './app';

/**
 * An address Cahokia has no page for, such as a mistyped link, shows a
 * "Page not found" page in the normal layout. The deployed site answers it
 * with 404 and every real page with 200 (WEB-106 in standards/docs/web.md);
 * `dx serve` answers every path with 200, so the statuses are only checked
 * on a deployed site.
 */
for (const path of ['/no-such-page', '/family-tree/no/such/page']) {
  test(`${path} shows the page-not-found page`, { tag: '@smoke' }, async ({ page }) => {
    const response = await page.goto(path);
    if (process.env.BASE_URL) {
      expect(response?.status()).toBe(404);
    }
    await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
    await expect(page).toHaveTitle('Page not found · Cahokia');
    await expect(page.getByText('Failed to parse route')).toHaveCount(0);
    // It isn't a page, so it names no canonical address.
    await expect(page.locator('link[rel="canonical"]')).toHaveCount(0);

    const header = page.locator('#header');
    await expect(header.getByRole('link', { name: 'Family Tree' })).toBeVisible();
  });
}

test('the page-not-found page leads home and to the family tree', { tag: '@smoke' }, async ({ page }) => {
  await page.goto('/no-such-page');
  await page.getByRole('link', { name: 'See the family tree' }).click();
  await expect(page).toHaveURL(/\/family-tree$/);
  await expect(page).toHaveTitle('Family Tree · Cahokia');

  await page.goto('/no-such-page');
  await page.getByRole('link', { name: 'Go to the home page' }).click();
  await expect(page).toHaveURL(/\/$/);
  await expect(page).toHaveTitle('Discover your ancestors · Cahokia');
});

test('every page answers 200 on the deployed site', { tag: '@smoke' }, async ({ request }) => {
  test.skip(!process.env.BASE_URL, '`dx serve` answers every path with 200');
  for (const path of ['/', '/about', '/history', '/explore', '/family-tree']) {
    const response = await request.get(path);
    expect(response.status(), path).toBe(200);
  }
});
