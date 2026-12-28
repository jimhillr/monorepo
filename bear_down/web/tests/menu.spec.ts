import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test, expect, appReady, type Page } from './app';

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
      '/teams/DET', '/schedule?team=DET', '/watch?team=DET', '/standings?team=DET',
      '/injuries?team=DET#det', '/stats/DET', '/how-it-works?team=DET',
      '/stats/KC?team=DET', '/rooting.json', '#marks', '/help?team=DET#privacy',
    ]);
    await menu(page).getByRole('link', { name: 'Picks' }).click();
    await expect(page).toHaveURL(/\/teams\/DET$/);
    await appReady(page);
    await expect(page.getByLabel('Your team')).toHaveValue('DET');

    // The picked week comes along in the menu, for the way back (BEAR-025).
    await page.goto('/standings?team=DET&week=2026-17');
    expect((await hrefs()).slice(1, 8)).toEqual([
      '/teams/DET?week=2026-17', '/schedule?team=DET&week=2026-17', '/watch?team=DET&week=2026-17',
      '/standings?team=DET&week=2026-17', '/injuries?team=DET&week=2026-17#det', '/stats/DET?week=2026-17',
      '/how-it-works?team=DET&week=2026-17',
    ]);

    // No team, or one that isn't a team, leaves the plain links.
    for (const search of ['', '?team=XYZ']) {
      await Object.getPrototypeOf(page).goto.call(page, `/standings${search}`);
      expect((await hrefs()).slice(1, 7)).toEqual(['/', '/schedule', '/watch', '/standings', '/injuries', '/stats']);
    }
  });

  // The dev server has no static pages: any page of its own will do, since
  // coming back is a fresh load of the app.
  test('Standings and back keeps what the games are ranked by', async ({ page }) => {
    const html = '<!DOCTYPE html><html lang="en-US"><head><title>NFL standings</title></head><body><a href="/">Picks</a></body></html>';
    await page.route(/\/standings$/, (route) => route.fulfill({ contentType: 'text/html', body: html }));
    const ranking = (name: string) => page.getByRole('button', { name });
    const kept = () => page.evaluate(() => sessionStorage.getItem('bear_down.ranking'));
    const there = async () => {
      await menu(page).getByRole('link', { name: 'Standings' }).click();
      await expect(page).toHaveTitle('NFL standings');
      await page.getByRole('link', { name: 'Picks' }).click();
      await appReady(page);
    };

    await page.goto('/');
    expect(await kept()).toBeNull();
    await ranking('Make the playoffs').click();
    await there();
    await expect(ranking('Make the playoffs')).toHaveAttribute('aria-pressed', 'true');
    await expect(page.locator('.explain')).toContainText("the Bears' playoff chances");
    await page.reload();
    await expect(ranking('Make the playoffs')).toHaveAttribute('aria-pressed', 'true');

    // Back on the Super Bowl, nothing is kept.
    await ranking('Bears Super Bowl').click();
    expect(await kept()).toBeNull();
    await there();
    await expect(ranking('Bears Super Bowl')).toHaveAttribute('aria-pressed', 'true');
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
    for (const [path, place] of [['/standings', 'Standings'], ['/injuries', 'Injuries'], ['/stats', 'Stats'], ['/stats/CHI', 'Stats']]) {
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
