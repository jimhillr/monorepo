import { test, expect } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * WEB-201 and WEB-306: the HTML itself carries this week's guide, written
 * by `bear_down page`, so the page is readable before the app runs or with
 * JavaScript off. The committed index.html holds the committed sample's.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

test.describe('Before the app runs', () => {
  test.use({ javaScriptEnabled: false });

  test('the page shows the guide without JavaScript', { tag: '@smoke' }, async ({ page }) => {
    await page.goto('/');
    const guide = page.locator('#prerender');
    await expect(guide.getByRole('heading', { level: 1, name: 'Bear Down' })).toBeVisible();
    // The guide also has a "Watch every game" heading, so find this week's by name.
    await expect(guide.getByRole('heading', { level: 2, name: /games to root for/ })).toBeVisible();
    await expect(guide.locator('li')).not.toHaveCount(0);
    await expect(guide).toContainText(/Chance to make the playoffs: \d/);
  });
});

test('the app replaces the plain guide with its own', async ({ page }) => {
  await page.clock.setFixedTime(new Date(sample.generated_at));
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect(page.locator('#prerender')).toHaveCount(0);
  await expect(page.getByRole('heading', { level: 1 })).toHaveCount(1);
});

test('the sample guide is in the committed page', async () => {
  const index = readFileSync(join(__dirname, '..', 'index.html'), 'utf8');
  expect(index).toContain('<div id="prerender"');
  expect((index.match(/<li>/g) ?? []).length).toBe(sample.games.length);
});
