import { test, expect, type Page } from './app';
import AxeBuilder from '@axe-core/playwright';

/**
 * The playoff picture if the scores hold (issues/live-playoff-picture.md),
 * against a stubbed live Worker and a stubbed results.json, at a fixed
 * clock: while a game is on, the Bears' guide says which seed they would
 * be, lists the seven seeds and labels it an estimate with the scores'
 * age; with no game on it shows nothing and never reads results.json.
 * The sample guide is 2026 week 12.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00');

type Game = Record<string, string | number>;

function game(id: string, state: string, away: number, home: number): Game {
  const [, , a, h] = id.split('_');
  return {
    id, state, kickoff: '2026-11-29T21:25:00Z', away: a, home: h,
    away_score: away, home_score: home, period: 3, clock: '4:12', possession: '',
    changed_at: '2026-11-29T21:59:00Z', final_check: 'unchecked',
  };
}

/** Bears 2-0, Lions 1-1, Packers 0-1, Vikings 0-1. */
const RESULTS = {
  format: 'bear-down-results/1',
  generated_at: '2026-11-29T12:00:00Z',
  season: 2026,
  games: [
    { id: '2026_01_GB_CHI', away: 'GB', home: 'CHI', winner: 'home' },
    { id: '2026_02_CHI_DET', away: 'CHI', home: 'DET', winner: 'away' },
    { id: '2026_03_DET_MIN', away: 'DET', home: 'MIN', winner: 'away' },
  ],
};

async function open(page: Page, games: Game[]): Promise<{ results: number }> {
  const asked = { results: 0 };
  await page.clock.setFixedTime(NOW);
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  const fetched = new Date(NOW.getTime() - 8000).toISOString().replace(/\.\d+Z$/, 'Z');
  await page.route('**/live/scoreboard.json', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      headers: { 'access-control-allow-origin': '*' },
      body: JSON.stringify({
        format: 'bear-down-live/1', state: 'live', source: 'balldontlie', fetched_at: fetched,
        next_poll_seconds: 15, games,
      }),
    }),
  );
  await page.route('**/results.json', (route) => {
    asked.results += 1;
    return route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(RESULTS) });
  });
  await page.goto('/');
  return asked;
}

test.describe('Live playoff picture', { tag: '@req:BEAR-015' }, () => {
  test('a game on shows the seed if the scores hold, labeled an estimate', async ({ page }) => {
    await open(page, [
      game('2026_12_ATL_MIN', 'in_progress', 21, 14),
      game('2026_12_SEA_SF', 'halftime', 7, 10),
    ]);
    const section = page.locator('section.live-picture');
    await expect(section.locator('h3')).toHaveText("If today's scores hold");
    await expect(section.locator('.live-picture-line')).toHaveText(
      'As it stands, the Bears would be the 1 seed in the NFC, at 2-0.',
    );
    await expect(section.locator('.live-picture-seeds li')).toHaveCount(7);
    await expect(section.locator('.live-picture-seeds li.mine')).toHaveText('Bears 2-0');
    await expect(section.locator('.live-picture-note')).toContainText(
      'An estimate, from live scores updated 8 seconds ago',
    );
    const axe = await new AxeBuilder({ page }).include('section.live-picture').withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
  });

  test('with no game on there is no picture and results.json is never read', async ({ page }) => {
    const asked = await open(page, [game('2026_12_NO_CIN', 'final', 20, 23)]);
    await expect(page.locator('li.game', { hasText: 'Saints at Bengals' }).locator('.live-score')).toHaveText(
      'Saints 20, Bengals 23 · Final',
    );
    await expect(page.locator('section.live-picture')).toHaveCount(0);
    expect(asked.results).toBe(0);
  });
});
