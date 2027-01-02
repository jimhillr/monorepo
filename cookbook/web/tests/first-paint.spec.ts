import { test, expect, type Page } from '@playwright/test';

/**
 * A page reads before the app starts and without it: release writes its
 * words into the page's own file (src/site.rs), and the app takes its place
 * once it has the recipe to show (src/first_paint.rs, src/content.rs).
 */

const live = !!process.env.BASE_URL;

/** Puts a copy in the page, as release does; `dx serve` has none. */
async function withCopy(page: Page) {
  await page.route('**/recipe/1', async (route) => {
    const response = await route.fetch();
    const html = (await response.text()).replace(
      '<div id="first-paint"></div>',
      '<div id="first-paint"><h1>The copy</h1></div>',
    );
    await route.fulfill({ response, body: html, contentType: 'text/html; charset=utf-8' });
  });
}

test.describe('Without the app', { tag: ['@smoke', '@req:COOK-001'] }, () => {
  test.use({ javaScriptEnabled: false });
  test.skip(!live, 'release writes the words into the page');

  test('a recipe and a plan can be read in full', async ({ page }) => {
    await page.goto('/recipe/1');
    await expect(page.locator('h1')).toHaveText(/Hoppin' John/);
    await expect(page.getByRole('heading', { name: 'Ingredients' })).toBeVisible();
    await expect(page.getByRole('heading', { name: 'Instructions' })).toBeVisible();
    await page.goto('/plan/1');
    await expect(page.locator('h1')).toHaveText('Meal Plan for Week 1');
    await expect(page.getByRole('heading', { name: 'Shopping List' })).toBeVisible();
    expect((await page.goto('/no-such-page'))?.status()).toBe(404);
  });
});

test.describe('While the app starts', () => {
  test.skip(live, 'the copy is put in by hand');

  test('the copy stays until the recipe has arrived, then goes', async ({ page }) => {
    await withCopy(page);
    let arrive = () => {};
    const arrived = new Promise<void>((resolve) => (arrive = resolve));
    await page.route('**/recipe/1.md', async (route) => {
      await arrived;
      await route.continue();
    });
    await page.goto('/recipe/1');
    await expect(page.locator('#main .is-waiting')).toBeAttached();
    await expect(page.getByRole('heading', { name: 'The copy' })).toBeVisible();
    await expect(page.locator('#main')).toBeHidden();

    arrive();
    await expect(page.locator('#first-paint')).toHaveCount(0);
    await expect(page.getByRole('heading', { name: 'Ingredients' })).toBeVisible();
  });

  test('a recipe that never arrives offers another try', async ({ page }) => {
    await page.route('**/recipe/2.md', (route) => route.abort());
    await page.goto('/recipe/2');
    const note = page.getByRole('alert');
    await expect(note).toContainText("We couldn't load this recipe");
    await page.unroute('**/recipe/2.md');
    await note.getByRole('button', { name: 'Try again' }).click();
    await expect(page.getByRole('heading', { name: 'Ingredients' })).toBeVisible();
    await expect(note).toHaveCount(0);
  });
});
