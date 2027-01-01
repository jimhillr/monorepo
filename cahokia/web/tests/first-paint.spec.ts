import { test, expect, type Page } from '@playwright/test';

/**
 * A page reads before the app starts and without it: release writes it into
 * the page's own file (src/site.rs), and the app's page takes its place once
 * it is drawn (src/first_paint.rs).
 */

const live = !!process.env.BASE_URL;

/** Puts a copy in the page, as release does; `dx serve` has none. */
async function withCopy(page: Page) {
  await page.route('**/about', async (route) => {
    const response = await route.fetch();
    const html = (await response.text()).replace(
      '<div id="first-paint"></div>',
      '<div id="first-paint"><h1>The copy</h1></div>',
    );
    // `dx serve` sends no type for /about, and WebKit downloads a page without one.
    await route.fulfill({ response, body: html, contentType: 'text/html; charset=utf-8' });
  });
}

test.describe('Without the app', { tag: '@smoke' }, () => {
  test.use({ javaScriptEnabled: false });
  test.skip(!live, 'release writes the page');

  test('the family tree shows, styled, with links to the other pages @req:CAHO-001', async ({
    page,
  }) => {
    await page.goto('/family-tree');
    await expect(page).toHaveTitle('Family Tree · Cahokia');
    await expect(page.locator('.family-tree-person')).toHaveCount(10);
    await expect(page.locator('.family-tree-name', { hasText: 'Thomas Reed' })).toBeVisible();
    // Without the stylesheets an SVG box is filled black.
    const box = page.locator('.family-tree-box').first();
    expect(await box.evaluate((el) => getComputedStyle(el).fill)).not.toBe('rgb(0, 0, 0)');

    expect((await page.goto('/no-such-page'))?.status()).toBe(404);
    await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
    await page.getByRole('link', { name: 'Go to the home page' }).click();
    await expect(page.getByRole('heading', { name: 'Discover your ancestors!' })).toBeVisible();
  });
});

test.describe('While the app starts', () => {
  test.skip(live, 'the copy is put in by hand');

  test('the copy stays until the app has drawn the page, then goes', async ({ page }) => {
    await withCopy(page);
    let arrive = () => {};
    const arrived = new Promise<void>((resolve) => (arrive = resolve));
    await page.route('**/*.wasm', async (route) => {
      await arrived;
      await route.continue();
    });
    await page.goto('/about', { waitUntil: 'commit' });
    await expect(page.getByRole('heading', { name: 'The copy' })).toBeVisible();

    arrive();
    await expect(page.locator('#first-paint')).toHaveCount(0);
    await expect(page.getByRole('heading', { name: 'About Cahokia' })).toBeVisible();
  });
});
