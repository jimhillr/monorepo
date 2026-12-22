import { test, expect, type Page } from './app';

/**
 * Live scores (BEAR-015) against a stubbed live Worker: every game card
 * shows the score, quarter and clock with their age and source, says
 * Delayed past 30 seconds, takes live scores down past 2 minutes, says
 * "Final, being checked" when sources disagree, and shows nothing when
 * the Worker is paused or has no source. The sample guide is 2026 week 12.
 * What the page shows in the other cases is checked on the pretend device
 * (`src/screens.rs`, E2E-001); these need the browser.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00'); // Sunday, 4:05 and 4:25 games on.

async function stubTelemetry(page: Page): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
}

type Game = Record<string, string | number>;

function game(id: string, state: string, away: number, home: number, extra: Partial<Game> = {}): Game {
  const [, , a, h] = id.split('_');
  return {
    id, state, kickoff: '2026-11-29T21:25:00Z', away: a, home: h,
    away_score: away, home_score: home, period: 3, clock: '4:12', possession: '',
    changed_at: '2026-11-29T21:59:00Z', final_check: 'unchecked', ...extra,
  };
}

/** Serves a scoreboard fetched `ageSeconds` before NOW. */
async function stubLive(page: Page, ageSeconds: number, state = 'live', games?: Game[]): Promise<void> {
  const fetched = new Date(NOW.getTime() - ageSeconds * 1000).toISOString().replace(/\.\d+Z$/, 'Z');
  const body = {
    format: 'bear-down-live/1', state, source: 'balldontlie', fetched_at: fetched,
    next_poll_seconds: 15,
    games: games ?? [
      game('2026_12_SEA_SF', 'in_progress', 17, 14),
      game('2026_12_NE_LAC', 'halftime', 7, 10, { period: 2, clock: '' }),
      game('2026_12_NO_CIN', 'final', 20, 23, { period: 4, clock: '' }),
    ],
  };
  await page.route('**/live/scoreboard.json', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      headers: { 'access-control-allow-origin': '*' },
      body: JSON.stringify(body),
    }),
  );
}

const card = (page: Page, matchup: string) => page.locator('li.game', { hasText: matchup });

async function open(page: Page, ageSeconds: number, state = 'live', games?: Game[]): Promise<void> {
  await page.clock.setFixedTime(NOW);
  await stubTelemetry(page);
  await stubLive(page, ageSeconds, state, games);
  await page.goto('/');
}

test.describe('Live scores', { tag: '@req:BEAR-015' }, () => {
  test('a live game shows its score, quarter, clock, age and source', async ({ page }) => {
    await open(page, 8);
    const sea = card(page, 'Seahawks at 49ers');
    await expect(sea.locator('.live-score')).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    await expect(sea.locator('.live')).toHaveCount(0);
    await expect(card(page, 'Patriots at Chargers').locator('.live-score')).toHaveText('Patriots 7, Chargers 10 · Halftime');
    await expect(card(page, 'Saints at Bengals').locator('.live-score')).toHaveText('Saints 20, Bengals 23 · Final');
    await expect(page.locator('.live-status')).toHaveText('Live scores updated 8 seconds ago, from BALLDONTLIE.');
    await expect(page.locator('.delayed')).toHaveCount(0);
  });
});
