import { test as base } from '@playwright/test';

/**
 * Playwright's `test`, whose `page.goto` waits until the app has taken over
 * the page. The live site's pages can be read before then (src/site.rs), but
 * not used: a test that pressed something in that moment would press nothing.
 * `dx serve` has no such copy, so there is nothing to wait for.
 *
 * Every spec about the app uses this one. Import Playwright's own for what a
 * page does before or without the app (first-paint.spec.ts).
 */
export const test = base.extend({
  page: async ({ page }, use) => {
    const goto = page.goto.bind(page);
    page.goto = async (...args) => {
      const response = await goto(...args);
      await page.waitForFunction(() => !document.getElementById('first-paint')?.firstChild);
      return response;
    };
    await use(page);
  },
});
