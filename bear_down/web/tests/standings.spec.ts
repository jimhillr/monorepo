import { expect, test } from '@playwright/test';

// BEAR-019 (decision 0018): the full standings are their own static page,
// written at build time by `bear_down standings`, so the menu only links
// to it and its first paint doesn't grow. The dev server doesn't build that
// page, so the page itself is checked on the live site after each deploy
// (@smoke) and by the CLI's own tests.
test.describe('standings', () => {
  test('the menu links to the full standings on its own page', async ({ page }) => {
    await page.goto('/');
    const link = page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Standings' });
    await expect(link).toBeVisible();
    await expect(link).toHaveAttribute('href', '/standings');
    // Nothing of the standings rides along with the guide.
    await expect(page.locator('h3', { hasText: 'playoff seeding' })).toHaveCount(0);
  });

  test('shows every division, both seedings, its source and the marks', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    await page.goto('/standings');
    await expect(page.locator('h1')).toContainText('NFL standings');
    for (const conference of ['AFC', 'NFC']) {
      await expect(page.getByRole('heading', { name: `${conference} playoff seeding` })).toBeVisible();
      for (const region of ['East', 'North', 'South', 'West']) {
        await expect(page.getByRole('heading', { name: `${conference} ${region}`, exact: true })).toBeVisible();
      }
    }
    await expect(page.locator('p.source')).toContainText('from the nflverse schedule and results, built');
    await expect(page.getByRole('heading', { name: 'What the marks mean' })).toBeVisible();
    await expect(page.locator('a[href^="http"]')).toHaveCount(0);
    // The same menu as the guide (decision 0021), with this page marked.
    await expect(page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Picks' })).toHaveAttribute('href', '/');
    await expect(page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Standings' })).toHaveAttribute('aria-current', 'page');
  });
});
