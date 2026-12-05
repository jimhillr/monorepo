import { test, expect, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * BEAR-007: games with a betting line use it, only games without one use
 * Elo, and the page says which. The sample guide's games all had a line;
 * one is relabelled as an Elo estimate here.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

async function serve(page: Page, json: unknown): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.route('**/rooting.json', (route) => route.fulfill({ json }));
}

test('each game says whether its win chance is from the betting line or Elo', { tag: ['@req:BEAR-007', '@smoke'] }, async ({ page }) => {
  const games = sample.games.map((game: Record<string, unknown>, i: number) =>
    i === 1 ? { ...game, odds_source: 'elo' } : game,
  );
  await serve(page, { ...sample, games });
  await page.goto('/');
  const meta = page.locator('li.game .meta');
  await expect(meta).toHaveCount(games.length);
  await expect(meta.filter({ hasText: /to win, from the betting line$/ })).toHaveCount(games.length - 1);
  await expect(meta.filter({ hasText: /to win, Elo estimate, no betting line yet$/ })).toHaveCount(1);
});

test('an older guide without a source still shows the win chance', { tag: '@req:BEAR-007' }, async ({ page }) => {
  const games = sample.games.map(({ odds_source: _, ...game }: Record<string, unknown>) => game);
  await serve(page, { ...sample, games });
  await page.goto('/');
  await expect(page.locator('li.game .meta').first()).toHaveText(/\d+% to win$/);
});
