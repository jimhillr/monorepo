import { test, expect, type Page } from './app';

/**
 * Live odds (the real-time plan's estimate loop, bear_down/issues
 * live-odds-estimate): while a game is on, the masthead shows the team's
 * odds moved along that game's published swing by its in-game win chance,
 * labeled an estimate with its age, beside the published odds and never in
 * their place, and the picks don't change. The sample guide is 2026 week 12
 * (Bears 11% to win the Super Bowl); Seahawks at 49ers swings it most
 * (1.5 points, 49ers 59% before kickoff, no betting line).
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

async function open(page: Page, ageSeconds: number, games: Game[], state = 'live'): Promise<void> {
  await page.clock.setFixedTime(NOW);
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  const fetched = new Date(NOW.getTime() - ageSeconds * 1000).toISOString().replace(/\.\d+Z$/, 'Z');
  const body = {
    format: 'bear-down-live/1', state, source: 'balldontlie', fetched_at: fetched,
    next_poll_seconds: 15, games,
  };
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

/**
 * Each game's pick, which an estimate must never change. (Its place in the
 * list can: a game on now moves by what it can still change, see
 * live-stakes.spec.ts.)
 */
async function ranking(page: Page): Promise<string[]> {
  await expect(page.locator('li.game').first()).toBeVisible();
  const picks = await page
    .locator('li.game')
    .evaluateAll((cards) =>
      cards.map((c) => `${c.getAttribute('data-game') ?? ''}: ${c.querySelector('.root')?.textContent ?? ''}`),
    );
  return picks.sort();
}

// The Seahawks up 28 with two minutes left: the 49ers' loss is all but
// certain, which moves the Bears' Super Bowl odds from 11.0% to about 11.9%.
const blowout = [game('2026_12_SEA_SF', 'in_progress', 31, 3)];

test.describe('Live odds', { tag: '@req:BEAR-015' }, () => {
  test('a live game moves the odds in a labeled estimate beside the published ones', async ({ page }) => {
    await open(page, 8, blowout);
    const published = page.locator('dl.odds').first();
    await expect(published.locator('.stat', { hasText: 'Win the Super Bowl' }).locator('dd')).toHaveText('11%');
    const estimate = page.locator('.live-odds');
    await expect(estimate.locator('.live-odds-head')).toHaveText('Live estimate');
    await expect(estimate.locator('.stat', { hasText: 'Win the Super Bowl' }).locator('dd')).toHaveText('12%');
    await expect(estimate.locator('.stat', { hasText: 'Make the playoffs' }).locator('dd')).toHaveText('97%');
    await expect(estimate.locator('.live-odds-note')).toHaveText(
      'Estimate from 1 live game, updated 8 seconds ago. The next full simulation replaces it, and it never changes a pick.',
    );
  });

  test('the estimate never changes the picks', async ({ page }) => {
    await open(page, 8, [], 'idle');
    await expect(page.locator('.live-odds')).toHaveCount(0);
    const before = await ranking(page);
    await page.unrouteAll({ behavior: 'ignoreErrors' });
    await open(page, 8, blowout);
    await expect(page.locator('.live-odds')).toBeVisible();
    expect(await ranking(page)).toEqual(before);
  });

  test('finals and games not yet on make no estimate', async ({ page }) => {
    await open(page, 8, [
      game('2026_12_SEA_SF', 'scheduled', 0, 0, { period: 0, clock: '', possession: '' }),
      game('2026_12_NO_CIN', 'final', 20, 23, { clock: '', possession: '' }),
    ]);
    await expect(page.locator('li.game[data-game="2026_12_NO_CIN"] .live-score')).toHaveText('Saints 20, Bengals 23 · Final');
    await expect(page.locator('.live-odds')).toHaveCount(0);
  });

  test('scores over 2 minutes old take the estimate down', async ({ page }) => {
    await open(page, 150, blowout);
    await expect(page.locator('.live-status')).toContainText('hidden until they catch up');
    await expect(page.locator('.live-odds')).toHaveCount(0);
  });
});
