import { expect, test } from '@playwright/test';

/**
 * WEB-306: something useful paints before the wasm runs. index.html holds
 * a copy of the header and of the first page (the home page, or a practice
 * page's Welcome card), shown while the app hasn't drawn anything, and
 * gone from the page once it has. tests/first_paint.rs keeps the copy's
 * styles in step with the Rust markup.
 */
for (const [path, words] of [
  ['/', ['Blue Eel', 'Writing made simple!', 'Begin']],
  ['/letter', ['Welcome!', 'Click start when you are ready to begin.', 'Start']],
  ['/word', ['Welcome!', 'Start']],
] as const) {
  test(`${path} paints its page before the wasm loads @smoke`, async ({ page }) => {
    // Hold the wasm back, as a slow phone network does.
    let release!: () => void;
    const held = new Promise<void>((resolve) => (release = resolve));
    await page.route('**/*.wasm', async (route) => {
      await held;
      await route.continue();
    });
    await page.goto(path);
    const copy = page.locator('#first-paint');
    await expect(copy).toBeVisible();
    for (const text of words) await expect(copy.getByText(text, { exact: true }).last()).toBeVisible();
    // Its buttons wait for the app's own.
    for (const button of await copy.locator('button').all()) await expect(button).toBeDisabled();

    release();
    await expect(page.locator('#main header')).toBeVisible();
    await expect(copy).toHaveCount(0);
  });
}

test('other pages paint only the header before the wasm loads @smoke', async ({ page }) => {
  await page.route('**/*.wasm', () => {});
  await page.goto('/congratulations');
  const copy = page.locator('#first-paint');
  await expect(copy.locator('header')).toBeVisible();
  await expect(copy.locator('#first-paint-home, #first-paint-practice')).toHaveCount(0);
});
