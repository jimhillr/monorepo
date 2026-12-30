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
    await expect(guide.locator('.odds')).toContainText(/Win the Super Bowl\s*[<>]?\d/);
    // The app's controls are drawn but wait for it.
    await expect(guide.locator('.team-picker select')).toBeDisabled();
  });

  test('a shared team link shows its own team without JavaScript', { tag: ['@smoke', '@req:BEAR-012'] }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the pages are written at build time; the dev server has none');
    await page.goto('/teams/DET');
    await expect(page).toHaveTitle('Restore the Roar: which NFL games to root for this week');
    await expect(page.locator('html')).toHaveAttribute('data-variant', 'det');
    await expect(page.locator('meta[property="og:title"]')).toHaveAttribute('content', /^Detroit Lions: /);
    await expect(page.locator('link[rel="canonical"]')).toHaveAttribute('href', /\/teams\/DET$/);
    const guide = page.locator('#prerender');
    await expect(guide.getByRole('heading', { level: 1 })).toHaveText('Restore the Roar');
    await expect(guide.locator('.ds-hero h2')).toContainText(/Detroit Lions\s+\d+-\d+/);
  });
});

/** Holds back requests for `pattern` until the returned function is called. */
async function hold(page: Page, pattern: string) {
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(pattern, async (route) => {
    await held;
    await route.fallback();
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
  const selectors = ['.brand', '.masthead-inner', '.site-nav', '.site-nav li:nth-child(7)', '.ds-hero', '.estimates', '.explain', '.games ol > li:nth-child(1)', '.games ol > li:nth-child(2)', '.games ol > li:nth-child(3)'];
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

/**
 * A team's own page (`teams/DET.html`, cli/src/team_pages.rs) is the
 * bundled index with that team's guide and colors in it. The dev server
 * has none, so this serves the dev index with the committed fixture, which
 * a CLI test keeps the same as what the deploy writes.
 */
test('the app takes over a shared team link with nothing moving and no other team', { tag: '@req:BEAR-012' }, async ({ page, rawGoto }) => {
  const lions = { ...sample, team: 'DET', banner: null };
  await page.clock.setFixedTime(new Date(sample.generated_at));
  const index = await (await page.request.get('/')).text();
  const fragment = readFileSync(join(__dirname, 'fixtures', 'prerender', 'teams-DET.html'), 'utf8');
  const html = index
    .replace(/<!-- prerender:start -->[\s\S]*<!-- prerender:end -->/, () => `<!-- prerender:start -->\n${fragment}<!-- prerender:end -->`)
    .replace('data-ds-default="bears"', 'data-ds-default="bears" data-variant="det"');
  await page.route((url) => url.pathname === '/teams/DET', (route) =>
    route.fulfill({ status: 200, contentType: 'text/html', body: html }),
  );
  await page.route('**/teams/DET.json', (route) => route.fulfill({ json: lions }));
  // Every team's colors the page ever has, from the first paint on.
  await page.addInitScript(() => {
    const seen = ((window as unknown as { variants: (string | null)[] }).variants = []) as (string | null)[];
    new MutationObserver(() => seen.push(document.documentElement?.getAttribute('data-variant') ?? null))
      .observe(document, { attributes: true, attributeFilter: ['data-variant'], subtree: true });
  });
  const releaseApp = await hold(page, '**/*.wasm');
  const releaseGuide = await hold(page, '**/teams/DET.json');
  await rawGoto('/teams/DET?arm=a');
  const prerendered = page.locator('#prerender');
  await expect(prerendered.locator('.ds-hero h2')).toContainText('Detroit Lions');
  await expect(page.locator('html')).toHaveAttribute('data-variant', 'det');
  await fontsLoaded(page);
  const firstPaint = await layout(page);
  releaseApp();
  await expect(page.locator('#main .ds-masthead')).toBeAttached();
  await expect(page.locator('#main')).toBeHidden();
  expect(await layout(page)).toEqual(firstPaint);
  releaseGuide();
  await expect(prerendered).toHaveCount(0);
  await expect(page.locator('#main .ds-hero h2')).toContainText('Detroit Lions');
  expect(await layout(page)).toEqual(firstPaint);
  await expect(page).toHaveURL(/\/teams\/DET\?arm=a$/);
  const variants = await page.evaluate(() => (window as unknown as { variants: (string | null)[] }).variants);
  expect(variants.filter((variant) => variant !== 'det')).toEqual([]);
});

test('the sample guide is in the committed page', async () => {
  const index = readFileSync(join(__dirname, '..', 'index.html'), 'utf8');
  expect(index).toContain('<div id="prerender"');
  expect((index.match(/<li class="game/g) ?? []).length).toBe(sample.games.length);
});

/**
 * Decision 0021 step 5: Threats, Schedule, Watch and How it works each
 * have a page of their own (`threats.html`, `schedule.html`, `watch.html`,
 * `how-it-works.html`), the
 * bundled index with that place prerendered (cli/src/places). The dev
 * server has no such pages, so these serve the dev index with the
 * committed fixtures in it, which a CLI test keeps the same as what the
 * deploy writes for the sample guide (with the watch plan fixture), the
 * sample record and the sample threats file.
 */
const threats = readFileSync(join(__dirname, 'fixtures', 'threats-chi.json'), 'utf8');
const watch = JSON.parse(readFileSync(join(__dirname, 'fixtures', 'watch-chi.json'), 'utf8'));
const PLACES = [
  {
    path: '/threats', file: 'threats.html', label: 'Threats', section: 'section.threats', waitsFor: '**/threats/CHI.json',
    selectors: ['.masthead-inner', '.site-nav', '#threats-title', '.threat-estimate', '.threat-key', '.threat-list li:nth-child(1)', '.threat-list li:nth-child(2)', '.threat-why', '.disagree-button', '.week-source'],
  },
  {
    path: '/schedule', file: 'schedule.html', label: 'Schedule', section: 'section.week-ahead', waitsFor: '**/rooting.json',
    selectors: ['.masthead-inner', '.site-nav', '#week-ahead-title', '.week-games li:nth-child(1)', '.week-games li:nth-child(2)', '.week-source'],
  },
  {
    path: '/watch', file: 'watch.html', label: 'Watch', section: 'section.watch', waitsFor: '**/rooting.json',
    selectors: ['.masthead-inner', '.site-nav', '.watch-head', '.watch-total', '.watch-flex', '.watch-flex-games li:nth-child(1)', '.watch-flex-cross', '.watch-games li:nth-child(1)', '.watch-costs'],
  },
  {
    path: '/how-it-works', file: 'how-it-works.html', label: 'How it works', section: 'section.accuracy', waitsFor: '**/record.json',
    selectors: ['.masthead-inner', '.site-nav', '#accuracy-title', '#how-accurate', '.calibration-wrap', '.model-version'],
  },
];

/**
 * The schedule's own stylesheet, which the app links only when it shows;
 * the deploy links it in the page's head (`week_ahead-<hash>.css`).
 */
async function weekAheadSheet(page: Page): Promise<string> {
  const other = await page.context().newPage();
  await other.goto('/schedule');
  const link = other.locator('link[href*="week_ahead"]').first();
  await link.waitFor({ state: 'attached' });
  const href = (await link.getAttribute('href')) ?? '';
  await other.close();
  return href;
}

/** Serves `place`'s page as the deploy writes it, and the sample guide with the watch plan. */
async function servePlace(page: Page, place: (typeof PLACES)[number], sheet = true) {
  const index = await (await page.request.get('/')).text();
  const fragment = readFileSync(join(__dirname, 'fixtures', 'prerender', place.file), 'utf8');
  let html = index.replace(/<!-- prerender:start -->[\s\S]*<!-- prerender:end -->/, `<!-- prerender:start -->\n${fragment}<!-- prerender:end -->`);
  if (sheet && place.path === '/schedule') {
    html = html.replace('</head>', `    <link rel="stylesheet" href="${await weekAheadSheet(page)}">\n</head>`);
  }
  await page.route((url) => url.pathname === place.path, (route) =>
    route.fulfill({ status: 200, contentType: 'text/html', body: html }),
  );
  await page.route('**/rooting.json', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify({ ...sample, watch }) }),
  );
  await page.route('**/threats/CHI.json', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: threats }),
  );
}

/** Where `selectors` are on the page. */
async function boxes(page: Page, selectors: string[]) {
  return page.evaluate(
    (selectors) =>
      selectors.map((selector) => {
        const box = document.querySelector(selector)?.getBoundingClientRect();
        return box ? [selector, Math.round(box.x), Math.round(box.y + scrollY), Math.round(box.width), Math.round(box.height)] : [selector];
      }),
    selectors,
  );
}

for (const place of PLACES) {
  test.describe(`${place.label} has a page of its own`, () => {
    test.describe('before the app runs', () => {
      test.use({ javaScriptEnabled: false });

      test(`shows ${place.label} without JavaScript`, async ({ page, rawGoto }) => {
        // The app links the schedule's sheet, so without it there is none to copy.
        await servePlace(page, place, false);
        await rawGoto(place.path);
        const prerendered = page.locator('#prerender');
        await expect(prerendered.locator(place.section)).toBeVisible();
        await expect(prerendered.getByRole('heading', { level: 2 }).first()).toBeVisible();
        await expect(prerendered.locator('.site-nav a[aria-current="page"]')).toHaveText(place.label);
        await expect(prerendered.locator('li.game')).toHaveCount(0);
      });
    });

    test('the app swaps it in with nothing moving and the same words', async ({ page, rawGoto }) => {
      await page.clock.setFixedTime(new Date(sample.generated_at));
      await servePlace(page, place);
      const releaseApp = await hold(page, '**/*.wasm');
      const releaseData = await hold(page, place.waitsFor);
      await rawGoto(`${place.path}?arm=a`);
      const prerendered = page.locator('#prerender');
      await expect(prerendered.locator(place.section)).toBeVisible();
      await fontsLoaded(page);
      const firstPaint = await boxes(page, place.selectors);
      const words = await prerendered.locator(place.section).innerText();
      releaseApp();
      await expect(page.locator('#main .ds-masthead')).toBeAttached();
      await expect(page.locator('#main')).toBeHidden();
      expect(await boxes(page, place.selectors)).toEqual(firstPaint);
      releaseData();
      await expect(prerendered).toHaveCount(0);
      const drawn = page.locator(`#main ${place.section}`);
      await expect(drawn).toBeVisible();
      await expect(page.locator('#main .site-nav a[aria-current="page"]')).toHaveText(place.label);
      expect(await boxes(page, place.selectors)).toEqual(firstPaint);
      expect(await drawn.innerText()).toEqual(words);
    });
  });
}
