import { expect, type Page } from '@playwright/test';
import { test } from './app';
import { followSiteLink } from './site-menu';

/**
 * WEB-101 and WEB-103 (standards/docs/web.md): every page has one title, one
 * description and one canonical address, its own. Every title used to read "CahokiaCahokia".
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

async function expectHead(page: Page, { path, title, description }: (typeof PAGES)[number]) {
  await expect(page).toHaveTitle(title);
  await expect(page.locator('head title')).toHaveCount(1);
  // Fails unless there is exactly one description.
  await expect(page.locator('meta[name="description"]')).toHaveAttribute('content', description);
  await expect(page.locator('link[rel="canonical"]')).toHaveAttribute(
    'href',
    `https://cahokia.jimhillr.com${path}`,
  );
}

for (const expected of PAGES) {
  test(`${expected.path} has its own title, description and address`, { tag: '@smoke' }, async ({ page }) => {
    await page.goto(expected.path);
    await expectHead(page, expected);
  });
}

test('the title, description and address follow you from page to page', async ({ page }) => {
  await page.goto('/');
  await expectHead(page, PAGES[0]);
  await followSiteLink(page, 'History');
  await expectHead(page, PAGES[2]);
  await page.goBack();
  await expectHead(page, PAGES[0]);

  // A page that isn't there has no address, and the next one has its own.
  await page.goto('/no-such-page');
  await expect(page.locator('link[rel="canonical"]')).toHaveCount(0);
  await page.getByRole('link', { name: 'See the family tree' }).click();
  await expectHead(page, PAGES[4]);
});
