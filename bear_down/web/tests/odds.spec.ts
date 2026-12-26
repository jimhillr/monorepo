import { test, expect, type Page } from './app';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * BEAR-007: games with a betting line use it, only games without one use
 * Elo, and the page says which. The sample guide's games all had a line;
 * one is relabelled as an Elo estimate here.
 * What the page shows in the other cases is checked on the pretend device
 * (`src/screens.rs`, E2E-001); these need the browser.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

async function serve(page: Page, json: unknown): Promise<void> {
  await page.route('**/api/{feedback,exposure,visit}', (route) =>
    route.fulfill({ status: 202 }),
  );
  await page.route('**/rooting.json', (route) => route.fulfill({ json }));
}

test('each game says whether its win chance is from the betting line or Elo', { tag: ['@req:BEAR-007', '@smoke'] }, async ({ page }) => {
  const games = sample.games.map((game: Record<string, unknown>, i: number) =>
    i === 1 ? { ...game, odds_source: 'elo' } : game,
  );
  await serve(page, { ...sample, games });
  await page.goto('/');
  // The card names the favorite; the chance and its source are one tap away.
  const meta = page.locator('li.game .meta');
  await expect(meta).toHaveCount(games.length);
  await expect(meta.filter({ hasText: /( favored|No favorite)$/ })).toHaveCount(games.length);
  await expect(meta.filter({ hasText: '%' })).toHaveCount(0);
  const chance = page.locator('li.game .why-disclosure .numbers');
  await expect(chance.filter({ hasText: /to win \(betting line\)$/ })).toHaveCount(games.length - 1);
  await expect(chance.filter({ hasText: /to win \(Elo, no line yet\)$/ })).toHaveCount(1);
  const card = page.locator('li.game').first();
  await expect(card.locator('.numbers').first()).toBeHidden();
  await card.locator('.why-disclosure > summary').click();
  await expect(card.locator('.numbers').first()).toBeVisible();
});
