import { test as base, expect, type Page } from '@playwright/test';

/**
 * The page's guide is prerendered into index.html in the app's own markup
 * (`bear_down page`), and the app keeps it until its own guide has loaded
 * (the 2026-12-13 load flicker fix). Until then the page holds two
 * mastheads and two lists of games, one hidden, so with JavaScript on,
 * `page.goto` and `page.reload` here wait for the app to take over before
 * a test looks at the page. prerender.spec.ts uses `rawGoto` to look at
 * the page before that.
 */
async function appReady(page: Page) {
  await page.waitForFunction(() => !document.getElementById('prerender'), null, { timeout: 30_000 });
}

export const test = base.extend<{ rawGoto: Page['goto'] }>({
  page: async ({ page, javaScriptEnabled }, use) => {
    if (javaScriptEnabled !== false) {
      const goto = page.goto.bind(page);
      const reload = page.reload.bind(page);
      page.goto = async (url, options) => {
        const response = await goto(url, options);
        await appReady(page);
        return response;
      };
      page.reload = async (options) => {
        const response = await reload(options);
        await appReady(page);
        return response;
      };
    }
    await use(page);
  },
  rawGoto: async ({ page }, use) => {
    await use((url, options) => Object.getPrototypeOf(page).goto.call(page, url, options));
  },
});

export { expect, type Page };
