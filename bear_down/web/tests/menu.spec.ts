import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test, expect, appReady, type Page } from './app';

/**
 * BEAR-022 (decision 0021): one menu, the same nine places in the same
 * order, on every page. The app's own places (Picks, Threats, Schedule, Watch,
 * How it works) change in place and each has a link; Standings, Matchups,
 * Injuries and Stats are static pages that carry the same menu, checked on the live
 * site after each deploy (@smoke) and by the CLI's own tests.
 */
const PLACES = ['Picks', 'Threats', 'Schedule', 'Watch', 'Standings', 'Matchups', 'Injuries', 'Stats', 'How it works'];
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
    // The tab names the place, so tabs, history and bookmarks tell them apart (WEB-101).
    await expect(page).toHaveTitle('Bear Down: which NFL games to root for this week');
    await page.evaluate(() => ((window as unknown as { stayed: boolean }).stayed = true));
    await menu(page).getByRole('link', { name: 'Schedule' }).click();
    await expect(page).toHaveURL(/\/schedule\?arm=a$/);
    await expect(current(page)).toHaveText('Schedule');
    await expect(page).toHaveTitle('Schedule: Bear Down');
    await expect(page.locator('section.week-ahead')).toBeVisible();
    await expect(page.locator('li.game')).toHaveCount(0);
    await menu(page).getByRole('link', { name: 'How it works' }).click();
    await expect(page).toHaveURL(/\/how-it-works\?arm=a$/);
    await expect(page.getByRole('heading', { level: 2, name: 'How it works' })).toBeVisible();
    await expect(page.locator('section.week-ahead')).toHaveCount(0);
    await expect(page).toHaveTitle('How it works: Bear Down');
    await page.goBack();
    await expect(current(page)).toHaveText('Schedule');
    await expect(page).toHaveTitle('Schedule: Bear Down');
    await expect(page.locator('section.week-ahead')).toBeVisible();
    await page.goBack();
    await expect(current(page)).toHaveText('Picks');
    await expect(page.locator('li.game').first()).toBeVisible();
    // None of that reloaded the page.
    expect(await page.evaluate(() => (window as unknown as { stayed?: boolean }).stayed)).toBe(true);
  });

  test('a shared link opens on its place', async ({ page }) => {
    await page.goto('/how-it-works');
    await expect(current(page)).toHaveText('How it works');
    await expect(page.locator('li.game')).toHaveCount(0);
    await page.goto('/schedule?team=KC');
    await expect(current(page)).toHaveText('Schedule');
    await expect(page).toHaveTitle('Schedule: Chiefs Kingdom');
    await expect(menu(page).getByRole('link', { name: 'Watch' })).toHaveAttribute('href', '/watch?team=KC');
  });

  test('an older ?view= link still opens its place, at its own address', async ({ page }) => {
    await page.goto('/?view=how&arm=a');
    await expect(current(page)).toHaveText('How it works');
    await expect(page).toHaveURL(/\/how-it-works\?arm=a$/);
    await page.goto('/?team=KC&view=schedule');
    await expect(current(page)).toHaveText('Schedule');
    await expect(page).toHaveURL(/\/schedule\?team=KC$/);
    // Back from a place goes to the one before, not to the old address.
    await menu(page).getByRole('link', { name: 'Watch' }).click();
    await page.goBack();
    await expect(page).toHaveURL(/\/schedule\?team=KC$/);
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

  test('the masthead is one row on a wide screen before the fonts arrive', async ({ page }) => {
    // The fallback font is wider. Beside nine places the cry broke in two,
    // the masthead grew 7px and the week bar sat lower than on Standings
    // until the fonts came (the live check after the 2026-12-30 deploy).
    await page.route(/\.(woff2?|ttf|otf)(\?|$)/, (route) => route.abort());
    const height = async () => Math.round((await page.locator('header').first().boundingBox())!.height);
    for (const width of [1100, 1280]) {
      await page.setViewportSize({ width, height: 720 });
      for (const team of ['CHI', 'DET', 'SF']) {
        await page.goto(`/schedule?team=${team}`);
        await expect(menu(page)).toBeVisible();
        // The menu's row and the bar's hairline.
        expect(await height(), `${team} at ${width}px`).toBe(57);
        expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
      }
    }
  });

  // The dev server has no static pages, so this serves the links `bear_down
  // standings` writes (cli/src/chrome.rs, whose tests pin them) with the real
  // script, read from disk; the @smoke test below walks the live pages.
  test('Standings and back stays on the fan\'s team', async ({ page }) => {
    const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));
    const script = readFileSync(join(__dirname, '..', '..', 'cli', 'src', 'fan_team.js'), 'utf8');
    const links = PLACES.map((label) => `<li><a href="/${label === 'Picks' ? '' : label.toLowerCase().replaceAll(' ', '-')}">${label}</a></li>`);
    const html = `<!DOCTYPE html><html lang="en-US"><head><title>NFL standings</title><script src="/pages.js"></script></head><body>
<a class="team-pill" href="/teams/KC">Chiefs</a><nav class="site-nav" aria-label="Site menu"><ul>${links.join('')}</ul></nav>
<main><a href="/stats/KC">Chiefs stats</a> <a href="/rooting.json">Data</a> <a href="#marks">Marks</a></main>
<footer><a href="/help#privacy">Privacy</a></footer></body></html>`;
    await page.route(/\/teams\/DET\.json$/, (route) => route.fulfill({ json: { ...sample, team: 'DET', banner: null } }));
    await page.route(/\/standings(\?.*)?$/, (route) => route.fulfill({ contentType: 'text/html', body: html }));
    await page.route('**/pages.js', (route) => route.fulfill({ contentType: 'text/javascript', body: script }));
    const hrefs = () => page.locator('a').evaluateAll((all) => all.map((a) => a.getAttribute('href')));

    await page.goto('/teams/DET');
    await menu(page).getByRole('link', { name: 'Standings' }).click();
    await expect(page).toHaveURL(/\/standings\?team=DET$/);
    expect(await hrefs()).toEqual([
      '/teams/KC', // the pill names its own team
      '/teams/DET', '/threats?team=DET', '/schedule?team=DET', '/watch?team=DET', '/standings?team=DET',
      '/matchups/DET', '/injuries?team=DET#det', '/stats/DET', '/how-it-works?team=DET',
      '/stats/KC?team=DET', '/rooting.json', '#marks', '/help?team=DET#privacy',
    ]);
    await menu(page).getByRole('link', { name: 'Picks' }).click();
    await expect(page).toHaveURL(/\/teams\/DET$/);
    await appReady(page);
    await expect(page.getByLabel('Your team')).toHaveValue('DET');

    // No team, or one that isn't a team, leaves the plain links.
    for (const search of ['', '?team=XYZ']) {
      await Object.getPrototypeOf(page).goto.call(page, `/standings${search}`);
      expect((await hrefs()).slice(1, 9)).toEqual(['/', '/threats', '/schedule', '/watch', '/standings', '/matchups', '/injuries', '/stats']);
    }
  });

  // An older version of the page kept a choice of ranking for the tab. There
  // is one list now (decision 0025), so the page deletes it.
  test('a ranking an older page kept is deleted, and the list stays the same', async ({ page }) => {
    await page.addInitScript(() => sessionStorage.setItem('bear_down.ranking', 'playoffs'));
    await page.goto('/');
    await appReady(page);
    await expect(page.locator('.explain')).toContainText("the Bears' Super Bowl chances");
    await expect(page.getByRole('group', { name: 'Rank games by' })).toHaveCount(0);
    expect(await page.evaluate(() => sessionStorage.getItem('bear_down.ranking'))).toBeNull();
  });

  test('the live league pages lead back to the fan\'s team', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the pages are written at build time; the dev server has none');
    for (const place of ['Standings', 'Injuries', 'Stats']) {
      await page.goto('/teams/DET');
      await menu(page).getByRole('link', { name: place }).click();
      await expect(current(page)).toHaveText(place);
      await menu(page).getByRole('link', { name: 'Picks' }).click();
      await expect(page).toHaveURL(/\/teams\/DET$/);
      await appReady(page);
      await expect(page.getByLabel('Your team')).toHaveValue('DET');
    }
  });

  test('the static pages carry the same menu', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the pages are written at build time; the dev server has none');
    for (const [path, place] of [['/standings', 'Standings'], ['/matchups', 'Matchups'], ['/matchups/CHI', 'Matchups'], ['/injuries', 'Injuries'], ['/stats', 'Stats'], ['/stats/CHI', 'Stats']]) {
      await Object.getPrototypeOf(page).goto.call(page, path);
      await expect(menu(page).getByRole('link')).toHaveText(PLACES);
      await expect(current(page)).toHaveText(place);
    }
    for (const path of ['/help', '/help/rooting-guide', '/help/watching', '/help/standings-injuries-stats', '/help/how-we-pick', '/help/how-we-pick-proof', '/money']) {
      await Object.getPrototypeOf(page).goto.call(page, path);
      await expect(menu(page).getByRole('link')).toHaveText(PLACES);
      await expect(current(page)).toHaveCount(0);
    }
  });
});
