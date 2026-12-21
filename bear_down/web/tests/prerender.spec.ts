import { test, expect, type Page } from './app';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * WEB-201 and WEB-306: the HTML itself carries this week's guide, written
 * by `bear_down page` (cli/src/prerender.rs) in the app's own markup, so
 * the page is readable before the app runs or with JavaScript off. The
 * committed index.html holds the committed sample's. The app keeps it
 * until its own guide has loaded and swaps it in one frame, with nothing
 * moving (the 2026-12-13 load flicker fix).
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

test.describe('Before the app runs', () => {
  test.use({ javaScriptEnabled: false });

  test('the page shows the guide without JavaScript', { tag: '@smoke' }, async ({ page }) => {
    await page.goto('/');
    const guide = page.locator('#prerender');
    await expect(guide.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(guide.locator('.ds-hero h2')).toContainText(/\d+-\d+/);
    await expect(guide.locator('li.game')).not.toHaveCount(0);
    await expect(guide.locator('.odds')).toContainText(/Make the playoffs\s*\d/);
    // The app's controls are drawn but wait for it.
    await expect(guide.locator('.team-picker select')).toBeDisabled();
  });

  // The schedule is its own page with the week ahead written in
  // (cli/src/week_page.rs, decision 0021 step 5). The dev server has no
  // such page, so it is checked on the live site after each deploy.
  test('the schedule lists the week without JavaScript', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    await page.goto('/schedule');
    const week = page.locator('#prerender section.week-ahead');
    await expect(week.getByRole('heading', { level: 2 })).toContainText('The week ahead');
    await expect(week.locator('li.week-game')).not.toHaveCount(0);
    await expect(page.locator('#prerender .site-nav [aria-current="page"]')).toHaveText('Schedule');
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', /\/schedule$/);
    // Its stylesheet is linked, so the rows are laid out at first paint.
    await expect(week.locator('ul.week-games').first()).toHaveCSS('list-style-type', 'none');
  });
});

/** Holds back requests for `pattern` until the returned function is called. */
async function hold(page: Page, pattern: string) {
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(pattern, async (route) => {
    await held;
    await route.continue();
  });
  return () => release();
}

/**
 * Waits for the faces the wordmark and the body text use. `document.fonts.ready`
 * alone can resolve before a busy browser has even asked for a face, and the
 * fallback font is wider.
 */
async function fontsLoaded(page: Page) {
  await page.evaluate(async () => {
    const faces = ['.brand-wordmark', 'body'].map((selector) => {
      const style = getComputedStyle(document.querySelector(selector) ?? document.body);
      return `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
    });
    await Promise.all(faces.map((face) => document.fonts.load(face)));
    await document.fonts.ready;
  });
}

/** Where the masthead, the scoreboard and the first cards are on the page. */
async function layout(page: Page) {
  const selectors = ['.brand', '.masthead-inner', '.site-nav', '.site-nav li:nth-child(7)', '.ds-hero', '.games-head', '.games ol > li:nth-child(1)', '.games ol > li:nth-child(2)', '.games ol > li:nth-child(3)'];
  return page.evaluate(
    (selectors) =>
      selectors.map((selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box ? [selector, Math.round(box.x), Math.round(box.y + scrollY), Math.round(box.width), Math.round(box.height)] : [selector];
      }),
    selectors,
  );
}

test('the app swaps in its guide with nothing moving', async ({ page, rawGoto }) => {
  await page.clock.setFixedTime(new Date(sample.generated_at));
  // First the page as it paints before the app's code arrives, then with
  // the app started but its guide not yet loaded.
  const releaseApp = await hold(page, '**/*.wasm');
  const releaseGuide = await hold(page, '**/rooting.json');
  // Arm A: arm B's lower line can turn a lower card into a pick.
  await rawGoto('/?arm=a');
  const prerendered = page.locator('#prerender');
  await expect(prerendered.locator('li.game').first()).toBeVisible();
  await fontsLoaded(page);
  const firstPaint = await layout(page);
  releaseApp();
  // The app has started but stays hidden behind the prerendered guide.
  await expect(page.locator('#main .ds-masthead')).toBeAttached();
  await expect(page.locator('#main')).toBeHidden();
  expect(await layout(page)).toEqual(firstPaint);
  releaseGuide();
  await expect(prerendered).toHaveCount(0);
  await expect(page.locator('#main li.game').first()).toBeVisible();
  await expect(page.getByRole('heading', { level: 1 })).toHaveCount(1);
  expect(await layout(page)).toEqual(firstPaint);
});

test('the schedule swaps in the app\'s week with nothing moving', { tag: '@smoke' }, async ({ page, rawGoto }) => {
  test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
  const releaseApp = await hold(page, '**/*.wasm');
  const releaseGuide = await hold(page, '**/rooting.json');
  await rawGoto('/schedule?arm=a');
  const prerendered = page.locator('#prerender');
  await expect(prerendered.locator('li.week-game').first()).toBeVisible();
  await fontsLoaded(page);
  const week = () =>
    page.evaluate(() =>
      ['.brand', '.site-nav', '.week-ahead h2', '.week-day', 'li.week-game:nth-of-type(1)', 'li.week-game:nth-of-type(2)'].map((selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box ? [selector, Math.round(box.x), Math.round(box.y + scrollY), Math.round(box.width), Math.round(box.height)] : [selector];
      }),
    );
  const firstPaint = await week();
  releaseApp();
  releaseGuide();
  await expect(prerendered).toHaveCount(0);
  await expect(page.locator('#main li.week-game').first()).toBeVisible();
  expect(await week()).toEqual(firstPaint);
});

test('the sample guide is in the committed page', async () => {
  const index = readFileSync(join(__dirname, '..', 'index.html'), 'utf8');
  expect(index).toContain('<div id="prerender"');
  expect((index.match(/<li class="game/g) ?? []).length).toBe(sample.games.length);
});
