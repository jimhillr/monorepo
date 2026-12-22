import { test, expect, type Page } from './app';

/**
 * Live games by stakes (bear_down/issues live-games-by-stakes, the
 * real-time plan's "What matters right now"): while games are on, each one
 * moves up or down the guide by how much it can still change the team's
 * odds, says how much that is, and has a "What if" tap with the team's
 * odds if it goes the other way. The sample guide is 2026 week 12 (Bears
 * 11% to win the Super Bowl); Seahawks at 49ers swings it most (49ers win:
 * 10.4%, Seahawks win: 11.9%), Patriots at Chargers far less. "What if"
 * also says where the Bears would be seeded, from a stubbed results.json.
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

/** Bears 2-0 before the week's games (the playoff picture's finals). */
const RESULTS = {
  format: 'bear-down-results/1',
  generated_at: '2026-11-29T12:00:00Z',
  season: 2026,
  games: [
    { id: '2026_01_GB_CHI', away: 'GB', home: 'CHI', winner: 'home' },
    { id: '2026_02_CHI_DET', away: 'CHI', home: 'DET', winner: 'away' },
  ],
};

async function open(page: Page, games: Game[], state = 'live'): Promise<void> {
  await page.clock.setFixedTime(NOW);
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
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

async function picks(page: Page): Promise<string[]> {
  await expect(page.locator('ol.picks li.game').first()).toBeVisible();
  return page.locator('ol.picks li.game').evaluateAll((cards) => cards.map((c) => c.getAttribute('data-game') ?? ''));
}

// The Seahawks up 28 with two minutes left, and the Patriots level with
// the Chargers in the fourth.
const blowout = game('2026_12_SEA_SF', 'in_progress', 31, 3);
const close = game('2026_12_NE_LAC', 'in_progress', 20, 20, { kickoff: '2026-11-29T21:05:00Z', clock: '5:00' });

test.describe('Live games by stakes', { tag: '@req:BEAR-015' }, () => {
  test('a blowout sinks and a close game rises', async ({ page }) => {
    await open(page, [], 'idle');
    const before = await picks(page);
    expect(before[0]).toBe('2026_12_SEA_SF');
    await expect(page.locator('.explain')).not.toContainText('game on now');
    await page.unrouteAll({ behavior: 'ignoreErrors' });
    await open(page, [blowout, close]);
    const after = await picks(page);
    expect(after[0]).toBe('2026_12_NE_LAC');
    expect(after.at(-1)).toBe('2026_12_SEA_SF');
    expect([...after].sort()).toEqual([...before].sort());
    await expect(page.locator('.explain')).toContainText('A game on now moves up or down by how much it can still change.');
    const lac = page.locator('li.game[data-game="2026_12_NE_LAC"]');
    await expect(lac.locator('.at-stake')).toHaveText(/^\S+% Super Bowl odds still at stake$/);
    await expect(page.locator('li.game[data-game="2026_12_WAS_ARI"] .at-stake')).toHaveCount(0);
  });

  test('"What if" shows the odds with the game going the other way', async ({ page }) => {
    await open(page, [blowout]);
    const card = page.locator('li.game[data-game="2026_12_SEA_SF"]');
    const whatIf = card.locator('details.what-if');
    await expect(whatIf.locator('summary')).toHaveText('What if the 49ers win?');
    await expect(whatIf.locator('dl')).toBeHidden();
    await whatIf.locator('summary').click();
    await expect(whatIf.locator('.stat', { hasText: 'Win the Super Bowl' }).locator('dd')).toHaveText('10%');
    await expect(whatIf.locator('.stat', { hasText: 'Make the playoffs' }).locator('dd')).toHaveText('98%');
    await expect(whatIf.locator('.what-if-picture')).toHaveText('The Bears would be the 1 seed in the NFC, at 2-0.');
    await expect(whatIf.locator('.what-if-note')).toHaveText('If the 49ers win. An estimate; it never changes a pick.');
  });

  test('games not on have no stake and no "What if"', async ({ page }) => {
    await open(page, [game('2026_12_NO_CIN', 'final', 20, 23, { clock: '', possession: '' })]);
    await expect(page.locator('li.game').first()).toBeVisible();
    await expect(page.locator('.what-if')).toHaveCount(0);
    await expect(page.locator('.at-stake')).toHaveCount(0);
  });
});
