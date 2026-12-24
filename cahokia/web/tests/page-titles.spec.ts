import { test, expect, type Page } from '@playwright/test';

/**
 * WEB-101 (standards/docs/web.md): every page has one title and one
 * description, its own. Every title used to read "CahokiaCahokia".
 *
 * Tagged `@smoke`, so after each deploy they also run against production,
 * where the Content Security Policy refuses a title set through `eval`.
 */
const PAGES = [
  { path: '/', title: 'Discover your ancestors · Cahokia', description: /family's history at a glance/ },
  { path: '/about', title: 'About · Cahokia', description: /named after/ },
  { path: '/history', title: 'History · Cahokia', description: /Monks Mound/ },
  { path: '/explore', title: 'Explore · Cahokia', description: /planned for exploring/ },
  { path: '/family-tree', title: 'Family Tree · Cahokia', description: /sample family/ },
];

async function expectHead(page: Page, { title, description }: (typeof PAGES)[number]) {
  await expect(page).toHaveTitle(title);
  await expect(page.locator('head title')).toHaveCount(1);
  // Fails unless there is exactly one description.
  await expect(page.locator('meta[name="description"]')).toHaveAttribute('content', description);
}

for (const expected of PAGES) {
  test(`${expected.path} has its own title and description`, { tag: '@smoke' }, async ({ page }) => {
    await page.goto(expected.path);
    await expectHead(page, expected);
  });
}

test('the title and description follow you from page to page', async ({ page }) => {
  await page.goto('/');
  await expectHead(page, PAGES[0]);
  await page.locator('.header-nav').getByRole('link', { name: 'History' }).click();
  await expectHead(page, PAGES[2]);
  await page.goBack();
  await expectHead(page, PAGES[0]);
});
