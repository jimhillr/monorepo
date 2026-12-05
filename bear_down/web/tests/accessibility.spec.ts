import { test, expect, type Page } from '@playwright/test';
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

    await expect(page.locator('html')).toHaveAttribute('lang', 'en');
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
      'https://jimhillr-bear-down.pages.dev/',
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

  test('broadcast masthead toggles scheme, collapses lower why lists, and scales text in accessible mode', async ({ page }) => {
    await stubTelemetry(page);
    // Before the week's kickoffs, so no game is marked played and closed.
    await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();

    await expect(page.getByRole('heading', { level: 1, name: 'Bear Down' })).toBeVisible();
    await expect(page.locator('header.ds-masthead')).toBeVisible();

    // Top two games keep their channel list open; lower games collapse it behind one tap.
    await expect(page.locator('li.game').nth(0).locator('details.why-disclosure')).toHaveJSProperty('open', true);
    await expect(page.locator('li.game').nth(2).locator('details.why-disclosure')).toHaveJSProperty('open', false);

    // 1-tap masthead scheme toggle writes data-scheme.
    await page.locator('button.scheme-toggle').click();
    await expect(page.locator('html')).toHaveAttribute('data-scheme', /^(light|dark)$/);

    // Token-driven type grows when accessible mode turns on (type-sizes-from-tokens).
    const sizeOf = () =>
      page.locator('li.game .teams').first().evaluate((el) => parseFloat(getComputedStyle(el).fontSize));
    const stdPx = await sizeOf();
    await page.locator('.ds-theme-picker').getByLabel('Accessible mode').selectOption('on');
    await expect(page.locator('html')).toHaveAttribute('data-a11y', 'on');
    const a11yPx = await sizeOf();
    expect(a11yPx).toBeGreaterThan(stdPx);
  });
});
