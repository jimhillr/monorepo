import { type Page } from '@playwright/test';
import { test } from './app';

/**
 * Takes the pictures in the reader guide (docs/user/README.md) from the
 * current build. It writes to the repo, so it runs only when asked. Run it
 * when the header, the recipe page or the shopping list changes, and check
 * that the alt text in the guide is still true:
 *   GUIDE_PICTURES=1 npx playwright test user-guide-pictures --project chromium
 */
const folder = '../docs/user';

const desktop = { width: 1280, height: 800 };
const phone = { width: 390, height: 780 };

const open = async (page: Page, size: typeof phone, path: string) => {
  await page.setViewportSize(size);
  await page.goto(path);
  await page.locator('main h1').waitFor();
  await page.getByText('Sign in', { exact: true }).waitFor();
  await page.evaluate(() => document.fonts.ready);
};

test.describe('Pictures in the reader guide', () => {
  test.skip(!process.env.GUIDE_PICTURES, 'set GUIDE_PICTURES=1 to retake them');
  test.use({ deviceScaleFactor: 2 });

  test('the home page on a computer', async ({ page }) => {
    await open(page, desktop, '/');
    await page.locator('main a', { hasText: "See today's recipe" }).waitFor();
    await page.screenshot({ path: `${folder}/desktop-home.png` });
  });

  test('a recipe on a phone', async ({ page }) => {
    await open(page, phone, '/recipe/188');
    await page.screenshot({ path: `${folder}/phone-recipe.png` });
  });

  test('a shopping list on a phone', async ({ page }) => {
    await open(page, phone, '/plan/48');
    await page.getByRole('heading', { name: /shopping list/i }).evaluate((heading) => {
      window.scrollTo(0, heading.getBoundingClientRect().top + window.scrollY - 90);
    });
    await page.screenshot({ path: `${folder}/phone-shopping-list.png` });
  });
});
