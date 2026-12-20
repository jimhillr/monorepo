import { expect, test } from '@playwright/test';

// BEAR-020 (decision 0018): this week's injury reports are their own static
// page, written at build time by `bear_down injuries` from nflverse, so the
// guide only links to it, opened on the chosen team's game. The dev server
// doesn't build that page, so the page itself is checked on the live site
// after each deploy (@smoke) and by the CLI's own tests.
test.describe('injuries', () => {
  test('the menu links to the injury reports on the chosen team', async ({ page }) => {
    await page.goto('/');
    const link = page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Injuries' });
    await expect(link).toBeVisible();
    await expect(link).toHaveAttribute('href', '/injuries#chi');
    // Nothing of the reports rides along with the guide.
    await expect(page.getByRole('columnheader', { name: 'Game status' })).toHaveCount(0);
  });

  test('shows each game, its source and date, and links nothing off the site', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    await page.goto('/injuries#chi');
    await expect(page.locator('h1')).toContainText('injury reports');
    // In season the page has the teams' reports and says where they come
    // from; out of season it says the season is over.
    const source = page.locator('p.source');
    if (await source.count()) {
      await expect(source).toContainText('from nflverse (CC-BY-4.0)');
      await expect(source).toContainText('this page was built');
      await expect(page.locator('#chi')).toHaveCount(1);
      await expect(page.getByRole('heading', { name: 'How to read a report' })).toBeVisible();
    } else {
      await expect(page.locator('main')).toContainText('season is over');
    }
    await expect(page.locator('a[href^="http"]')).toHaveCount(0);
    await expect(page.locator('img')).toHaveCount(0);
    await expect(page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Picks' })).toHaveAttribute('href', '/');
  });
});
