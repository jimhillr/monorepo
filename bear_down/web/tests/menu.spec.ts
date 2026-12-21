import { test, expect, type Page } from './app';

/**
 * BEAR-022 (decision 0021): one menu, the same seven places in the same
 * order, on every page. The app's own places (Picks, Schedule, Watch, How
 * it works) change in place and each has a link; Standings, Injuries and
 * Stats are static pages that carry the same menu, checked on the live
 * site after each deploy (@smoke) and by the CLI's own tests.
 */
const PLACES = ['Picks', 'Schedule', 'Watch', 'Standings', 'Injuries', 'Stats', 'How it works'];
const menu = (page: Page) => page.getByRole('navigation', { name: 'Site menu' });
const current = (page: Page) => menu(page).locator('a[aria-current="page"]');

test.describe('one menu on every page', { tag: '@req:BEAR-022' }, () => {
  test('lists every place once, in order, and marks where you are', { tag: '@smoke' }, async ({ page }) => {
    await page.goto('/');
    await expect(menu(page)).toHaveCount(1);
    await expect(menu(page).getByRole('link')).toHaveText(PLACES);
    await expect(current(page)).toHaveText('Picks');
    // What the menu replaced is gone from the guide: nothing is linked twice.
    await expect(page.locator('main').getByRole('link', { name: /standings|injury reports|stats/i })).toHaveCount(0);
    await expect(page.locator('header').getByLabel(/home TV market/)).toHaveCount(0);
  });

  test('the app\'s own places change in place, keep the address and follow Back', async ({ page }) => {
    await page.goto('/?arm=a');
    await page.evaluate(() => ((window as unknown as { stayed: boolean }).stayed = true));
    await menu(page).getByRole('link', { name: 'Schedule' }).click();
    await expect(page).toHaveURL(/\/schedule\?arm=a$/);
    await expect(current(page)).toHaveText('Schedule');
    await expect(page.locator('section.week-ahead')).toBeVisible();
    await expect(page.locator('li.game')).toHaveCount(0);
    await menu(page).getByRole('link', { name: 'How it works' }).click();
    await expect(page).toHaveURL(/\?arm=a&view=how$/);
    await expect(page.getByRole('heading', { level: 2, name: 'How it works' })).toBeVisible();
    await expect(page.locator('section.week-ahead')).toHaveCount(0);
    await page.goBack();
    await expect(current(page)).toHaveText('Schedule');
    await expect(page.locator('section.week-ahead')).toBeVisible();
    await page.goBack();
    await expect(current(page)).toHaveText('Picks');
    await expect(page.locator('li.game').first()).toBeVisible();
    // None of that reloaded the page.
    expect(await page.evaluate(() => (window as unknown as { stayed?: boolean }).stayed)).toBe(true);
  });

  test('a shared link opens on its place', async ({ page }) => {
    await page.goto('/?view=how');
    await expect(current(page)).toHaveText('How it works');
    await expect(page.locator('li.game')).toHaveCount(0);
    await page.goto('/schedule');
    await expect(current(page)).toHaveText('Schedule');
    await expect(page.locator('section.week-ahead')).toBeVisible();
    // The schedule's old address still opens it.
    await page.goto('/?view=schedule');
    await expect(current(page)).toHaveText('Schedule');
  });

  test('fits a phone without scrolling the page sideways', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto('/');
    await expect(menu(page)).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    // Every place can be reached: the menu scrolls inside itself.
    await menu(page).getByRole('link', { name: 'How it works' }).scrollIntoViewIfNeeded();
    await expect(menu(page).getByRole('link', { name: 'How it works' })).toBeInViewport();
    for (const link of await menu(page).getByRole('link').all()) {
      expect((await link.boundingBox())!.height).toBeGreaterThanOrEqual(44);
    }
  });

  test('the static pages carry the same menu', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the pages are written at build time; the dev server has none');
    for (const [path, place] of [['/standings', 'Standings'], ['/injuries', 'Injuries'], ['/stats', 'Stats'], ['/stats/CHI', 'Stats']]) {
      await Object.getPrototypeOf(page).goto.call(page, path);
      await expect(menu(page).getByRole('link')).toHaveText(PLACES);
      await expect(current(page)).toHaveText(place);
    }
    for (const path of ['/help', '/help/rooting-guide', '/help/watching', '/help/standings-injuries-stats', '/money']) {
      await Object.getPrototypeOf(page).goto.call(page, path);
      await expect(menu(page).getByRole('link')).toHaveText(PLACES);
      await expect(current(page)).toHaveCount(0);
    }
  });
});
