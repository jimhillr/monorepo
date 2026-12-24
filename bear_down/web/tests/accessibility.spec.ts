import { test, expect, type Page } from './app';
import AxeBuilder from '@axe-core/playwright';

/**
 * Page head metadata (WEB-101, WEB-102, WEB-108) and WCAG 2 A/AA
 * accessibility checks for the bear_down page.
 */
async function stubTelemetry(page: Page): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
}

test.describe('Page head and accessibility', () => {
  test('has an icon, so browsers don\'t log a favicon 404', { tag: '@smoke' }, async ({ page }) => {
    const missing: string[] = [];
    page.on('response', (response) => {
      if (response.status() === 404 && /favicon/.test(response.url())) missing.push(response.url());
    });
    await stubTelemetry(page);
    await page.goto('/');
    await expect(page.locator('li.game').first()).toBeVisible();
    const href = await page.locator('link[rel="icon"]').getAttribute('href');
    expect(href).toBe('/favicon.svg');
    expect(missing).toEqual([]);
  });

  test('sets lang, title, description and Open Graph tags', { tag: '@smoke' }, async ({ page }) => {
    await stubTelemetry(page);
    await page.goto('/');
    await expect(page.locator('li.game').first()).toBeVisible();

    await expect(page.locator('html')).toHaveAttribute('lang', 'en-US');
    await expect(page).toHaveTitle('Bear Down: which NFL games to root for this week');

    const title = await page.title();
    expect(title.length).toBeLessThanOrEqual(60);

    const description = await page.locator('meta[name="description"]').getAttribute('content');
    expect(description).toBeTruthy();
    expect(description!.length).toBeGreaterThanOrEqual(70);
    expect(description!.length).toBeLessThanOrEqual(160);

    await expect(page.locator('meta[name="viewport"]')).toHaveAttribute(
      'content',
      /width=device-width/,
    );
    await expect(page.locator('meta[property="og:type"]')).toHaveAttribute('content', 'website');
    await expect(page.locator('meta[property="og:title"]')).toHaveAttribute('content', title);
    await expect(page.locator('meta[property="og:description"]')).toHaveAttribute(
      'content',
      description!,
    );
    await expect(page.locator('meta[property="og:url"]')).toHaveAttribute(
      'content',
      'https://bear-down.jimhillr.com/',
    );
  });

  test('home page has no WCAG 2 A/AA accessibility violations', { tag: '@smoke' }, async ({ page }) => {
    await stubTelemetry(page);
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();

    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa'])
      .analyze();

    expect(results.violations).toEqual([]);
  });

  // WCAG 2.2 adds target size (2.5.8), and the narrowest phones wrap lines
  // that fit elsewhere, so the whole page is scanned at 320 px too.
  test('home page meets WCAG 2.2 AA on a 320 px phone', async ({ page }) => {
    await stubTelemetry(page);
    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();
    await expect(page.locator('.footer-line').getByRole('link', { name: 'How it works' })).toBeVisible();

    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'])
      .analyze();

    expect(results.violations).toEqual([]);
  });

  test('broadcast masthead toggles scheme, collapses lower why lists, and scales text in accessible mode', async ({ page }) => {
    await stubTelemetry(page);
    // Before the week's kickoffs, so no game is marked played and closed.
    await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();

    await expect(page.getByRole('heading', { level: 1, name: 'Bear Down' })).toBeVisible();
    await expect(page.locator('header.ds-masthead')).toBeVisible();

    // Every card is quiet: why and feedback wait behind one tap (decision 0021, part 3).
    await expect(page.locator('li.game').nth(0).locator('details.why-disclosure')).toHaveJSProperty('open', false);
    await expect(page.locator('details.fold-quiet')).toHaveJSProperty('open', false);

    // 1-tap masthead scheme toggle writes data-scheme.
    await page.locator('button.ds-scheme-toggle').click();
    await expect(page.locator('html')).toHaveAttribute('data-scheme', /^(light|dark)$/);

    // Token-driven type grows when the device asks for more contrast
    // (type-sizes-from-tokens); accessible mode follows the device setting.
    const sizeOf = () =>
      page.locator('li.game .teams').first().evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
    const stdPx = await sizeOf();
    await page.emulateMedia({ contrast: 'more' });
    await expect.poll(sizeOf).toBeGreaterThan(stdPx);
  });
});

// The static pages `bear_down` writes at build time (decision 0021, part 5)
// share the app's look: its masthead, fonts and colors, light and dark.
// The dev server doesn't build them, so they are checked on the live site
// after each deploy (@smoke) and by the CLI's own tests.
test.describe('Static pages in the app look', () => {
  const pages = ['/standings', '/injuries#chi', '/stats/CHI', '/stats/DET', '/stats', '/help', '/money'];
  for (const scheme of ['light', 'dark'] as const) {
    for (const path of pages) {
      test(`${path} in ${scheme} has no WCAG 2 A/AA accessibility violations`, { tag: '@smoke' }, async ({ page }) => {
        test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
        await page.emulateMedia({ colorScheme: scheme });
        await page.goto(path);
        await expect(page.locator('header.ds-masthead')).toBeVisible();
        await expect(page.getByRole('navigation', { name: 'Site menu' })).toBeVisible();
        await expect(page.locator('html')).toHaveAttribute('data-theme', 'bears');
        // The design system's tokens reached the page.
        const accent = await page.evaluate(() =>
          getComputedStyle(document.documentElement).getPropertyValue('--ds-color-accent').trim(),
        );
        expect(accent).not.toBe('');

        const results = await new AxeBuilder({ page })
          .withTags(['wcag2a', 'wcag2aa'])
          .analyze();
        expect(results.violations).toEqual([]);
      });
    }
  }

  test('a team\'s stats page wears its colors, and the toggle keeps light or dark', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    await page.goto('/stats/DET');
    await expect(page.locator('html')).toHaveAttribute('data-variant', 'det');
    const toggle = page.locator('button.ds-scheme-toggle');
    await expect(toggle).toBeVisible();
    await toggle.click();
    const scheme = await page.locator('html').getAttribute('data-scheme');
    expect(scheme).toMatch(/^(light|dark)$/);
    await page.goto('/standings');
    await expect(page.locator('html')).toHaveAttribute('data-scheme', scheme!);
  });

  test('injuries open on the game the address names, the others closed', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    await page.goto('/injuries');
    const games = page.locator('details.report-game');
    test.skip((await games.count()) === 0, 'out of season, or the reports could not be read');
    await expect(page.locator('details.report-game[open]')).toHaveCount(0);
    const id = await games.first().locator('.report-body > span[id]').first().getAttribute('id');
    await page.goto(`/injuries#${id}`);
    await expect(page.locator('details.report-game[open]')).toHaveCount(1);
    await expect(games.first()).toHaveJSProperty('open', true);
  });
});
