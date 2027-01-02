import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';

/**
 * Pages don't jump while they load (WEB-303 in standards/docs/web.md): the
 * stylesheets are in the HTML the server sends, not added once the app
 * starts, and on a phone the menu starts closed.
 */

const pages = ['/', '/recipe/100', '/plan/1'];

type Watched = Window & { layoutShift: number; sidebarClassChanges: (string | null)[] };

test.describe('Loading without layout shift', () => {
  test('the HTML links every stylesheet before the app starts', async ({ request }) => {
    const html = await (await request.get('/')).text();
    const head = html.slice(0, html.indexOf('</head>'));
    for (const sheet of ['tokens', 'base', 'header', 'sidebar', 'home', 'recipe', 'plan', 'book', 'privacy']) {
      expect(head).toMatch(new RegExp(`<link rel="stylesheet" href="[^"]*/${sheet}-[^"/]*\\.css"`));
    }
  });

  for (const viewport of [
    { width: 375, height: 667 },
    { width: 1280, height: 720 },
  ]) {
    test.describe(`${viewport.width} px wide`, () => {
      test.use({ viewport });

      for (const path of pages) {
        test(`${path} shifts less than 0.1`, async ({ page, browserName }) => {
          test.skip(browserName !== 'chromium', 'only Chromium reports layout shifts');
          await page.addInitScript(() => {
            const watched = window as unknown as Watched;
            watched.layoutShift = 0;
            new PerformanceObserver((list) => {
              for (const entry of list.getEntries()) {
                watched.layoutShift += (entry as unknown as { value: number }).value;
              }
            }).observe({ type: 'layout-shift', buffered: true });
          });
          await page.goto(path);
          await pageReady(page);
          await expect(page.locator('#header')).toBeVisible();
          // Late stylesheets, fonts and the menu's 0.3 s slide have settled.
          await page.waitForTimeout(1000);
          const shift = await page.evaluate(() => (window as unknown as Watched).layoutShift);
          expect(shift).toBeLessThan(0.1);
        });
      }
    });
  }

  test('on a phone the menu starts closed instead of opening and closing', async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await page.addInitScript(() => {
      const watched = window as unknown as Watched;
      watched.sidebarClassChanges = [];
      new MutationObserver((changes) => {
        for (const change of changes) {
          if ((change.target as Element).id === 'sidebar') {
            watched.sidebarClassChanges.push(change.oldValue);
          }
        }
      }).observe(document, { subtree: true, attributeFilter: ['class'], attributeOldValue: true });
    });
    await page.goto('/');
    await pageReady(page);
    await expect(page.locator('#sidebar')).toHaveClass('hidden');
    expect(
      await page.evaluate(() => (window as unknown as Watched).sidebarClassChanges),
    ).toEqual([]);
  });
});
