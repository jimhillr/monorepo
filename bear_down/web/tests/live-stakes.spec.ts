import { test, expect, type Page } from './app';

/**
 * What a game on now would settle (decision 0024, point 5): its card has a
 * "What if" tap with where the Bears would be seeded if it goes the other
 * way, from a stubbed results.json, and never any odds. The sample guide is
 * 2026 week 12, with no magic numbers yet; what those say is checked on the
 * pretend device (`src/screens.rs`, E2E-001). This needs the browser.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00'); // Sunday, 4:05 and 4:25 games on, clock fixed.

type Game = Record<string, string | number>;

function game(id: string, state: string, away: number, home: number, extra: Partial<Game> = {}): Game {
  const [, , a, h] = id.split('_');
  return {
    id, state, kickoff: '2026-11-29T21:25:00Z', away: a, home: h,
    away_score: away, home_score: home, period: 4, clock: '2:00', possession: a,
    changed_at: '2026-11-29T21:59:00Z', final_check: 'unchecked', ...extra,
  };
}

/** The Bears and the Vikings both 1-0 before the week's games. */
const RESULTS = {
  format: 'bear-down-results/1',
  generated_at: '2026-11-29T12:00:00Z',
  season: 2026,
  games: [
    { id: '2026_01_GB_CHI', away: 'GB', home: 'CHI', winner: 'home' },
    { id: '2026_02_MIN_DET', away: 'MIN', home: 'DET', winner: 'away' },
  ],
};

async function open(page: Page, games: Game[], state = 'live'): Promise<void> {
  await page.clock.setFixedTime(NOW);
  await page.route('**/api/{feedback,exposure,visit}', (route) =>
    route.fulfill({ status: 202 }),
  );
  const fetched = new Date(NOW.getTime() - 8000).toISOString().replace(/\.\d+Z$/, 'Z');
  const body = {
    format: 'bear-down-live/1', state, source: 'balldontlie', fetched_at: fetched,
    next_poll_seconds: 15, games,
  };
  await page.route('**/results.json', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(RESULTS) }),
  );
  await page.route('**/live/scoreboard.json', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'application/json',
      headers: { 'access-control-allow-origin': '*' },
      body: JSON.stringify(body),
    }),
  );
  // One arm, so each visit shows the same picks (the A/B test picks one at random).
  await page.goto('/?arm=a');
}

test.describe('What a game on now would settle', { tag: '@req:BEAR-015' }, () => {
  test('"What if" shows the seed with the game going the other way', async ({ page }) => {
    await open(page, [game('2026_12_ATL_MIN', 'in_progress', 14, 21), game('2026_12_SEA_SF', 'in_progress', 31, 3)]);
    const card = page.locator('li.game[data-game="2026_12_ATL_MIN"]');
    // The sample's side in it isn't proven, so the card is in the folded list.
    await page.locator('details.fold', { has: card }).locator('> summary').click();
    const whatIf = card.locator('details.what-if');
    await expect(whatIf.locator('summary')).toHaveText('What if the Falcons win?');
    await expect(whatIf.locator('.what-if-line')).toBeHidden();
    await whatIf.locator('summary').click();
    await expect(whatIf.locator('.what-if-line')).toHaveText('The Bears would be the 2 seed in the NFC, at 1-0.');
    // The Bears keep their seed either way, so that game asks nothing.
    await expect(page.locator('li.game[data-game="2026_12_SEA_SF"] .live-score')).toBeVisible();
    await expect(page.locator('li.game[data-game="2026_12_SEA_SF"] details.what-if')).toHaveCount(0);
    await expect(page.getByText('Live estimate')).toHaveCount(0);
  });
});
