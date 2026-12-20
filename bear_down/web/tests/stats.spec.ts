import { expect, test } from '@playwright/test';

// BEAR-021 (decision 0018): team and player stats are their own static
// pages, written at build time by `bear_down stats`, so the guide only
// links to its team's page and its first paint doesn't grow. The dev
// server doesn't build those pages, so they are checked on the live site
// after each deploy (@smoke) and by the CLI's own tests.
test.describe('team stats', () => {
  test('the menu links to its team stats on their own page', async ({ page }) => {
    await page.goto('/');
    const link = page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Stats' });
    await expect(link).toBeVisible();
    await expect(link).toHaveAttribute('href', '/stats/CHI');
    // Nothing of the stats rides along with the guide.
    await expect(page.getByRole('heading', { name: 'League leaders' })).toHaveCount(0);
  });

  test('show the season ranks, the leaders and their source', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the pages are written at build time; the dev server has none');
    await page.goto('/stats/CHI');
    await expect(page.locator('h1')).toContainText('Chicago Bears stats');
    await expect(page.locator('p.source')).toContainText('Stats from nflverse (CC-BY-4.0)');
    for (const heading of ['Season', 'Last game', 'Leaders']) {
      await expect(page.getByRole('heading', { name: heading, exact: true })).toBeVisible();
    }
    await expect(page.getByRole('row', { name: /Points a game/ })).toContainText('of 32');
    await expect(page.locator('a[href^="http"]')).toHaveCount(0);
    await page.getByRole('link', { name: 'League leaders and every team' }).click();
    await expect(page.getByRole('heading', { name: 'League leaders' })).toBeVisible();
    await expect(page.locator('a[href="/stats/KC"]')).toBeVisible();
  });
});
