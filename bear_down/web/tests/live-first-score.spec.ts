import { test, expect, type Page } from './app';

/**
 * The first live score comes at once (BEAR-015, `src/live_poll.rs`): the
 * page asks as it opens, asks again within seconds when that fails, and
 * asks the moment a tab that opened hidden is seen. Only then does the
 * 15-second pace start. The live Worker is stubbed.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00'); // Sunday, 4:05 and 4:25 games on.
const SCORE = 'Seahawks 17, 49ers 14 · Q3 4:12';
/** Well under the 15-second pace, so a pass means the page didn't wait for it. */
const SOON = { timeout: 8_000 };

/** Answers each ask with the next of `statuses`, then 200, and counts the asks. */
async function stubLive(page: Page, statuses: number[] = []): Promise<{ asks: number }> {
  const seen = { asks: 0 };
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.route('**/v1/live/scoreboard.json', (route) => {
    const status = statuses[seen.asks] ?? 200;
    seen.asks += 1;
    return route.fulfill({
      status,
      contentType: 'application/json',
      headers: { 'access-control-allow-origin': '*' },
      body: status !== 200 ? '{"error":"slow_down"}' : JSON.stringify({
        format: 'bear-down-live/1', state: 'live', source: 'balldontlie', fetched_at: '2026-11-29T21:59:52Z',
        next_poll_seconds: 15,
        games: [{
          id: '2026_12_SEA_SF', state: 'in_progress', kickoff: '2026-11-29T21:25:00Z', away: 'SEA', home: 'SF',
          away_score: 17, home_score: 14, period: 3, clock: '4:12', possession: '',
          changed_at: '2026-11-29T21:59:00Z', final_check: 'unchecked',
        }],
      }),
    });
  });
  return seen;
}

/** Makes the page say it is hidden, or shown again. */
async function setHidden(page: Page, hidden: boolean): Promise<void> {
  await page.evaluate((value) => {
    Object.defineProperty(document, 'hidden', { configurable: true, get: () => value });
    document.dispatchEvent(new Event('visibilitychange'));
  }, hidden);
}

const score = (page: Page) => page.locator('li.game', { hasText: 'Seahawks at 49ers' }).locator('.live-score');

test.describe('The first live score', { tag: '@req:BEAR-015' }, () => {
  test.beforeEach(async ({ page }) => {
    await page.clock.setFixedTime(NOW);
  });

  test('a failed first ask is tried again within seconds', async ({ page }) => {
    const seen = await stubLive(page, [503, 503]);
    await page.goto('/');
    await expect(score(page)).toHaveText(SCORE, SOON);
    // The 15-second pace starts now: no more asks right after the score.
    await page.waitForTimeout(4_000);
    expect(seen.asks).toBe(3);
  });

  test('a page told to slow down does not ask again quickly', async ({ page }) => {
    const seen = await stubLive(page, [429]);
    await page.goto('/');
    await expect.poll(() => seen.asks).toBe(1);
    await page.waitForTimeout(5_000);
    expect(seen.asks).toBe(1);
  });

  test('a tab that opens hidden asks the moment it is seen', async ({ page }) => {
    await page.addInitScript(() => {
      Object.defineProperty(document, 'hidden', { configurable: true, get: () => true });
    });
    const seen = await stubLive(page);
    await page.goto('/');
    await page.waitForTimeout(1_000);
    expect(seen.asks).toBe(0);
    await setHidden(page, false);
    await expect(score(page)).toHaveText(SCORE, { timeout: 3_000 });
    expect(seen.asks).toBe(1);
  });

  test('a tab back after its wait has run out asks at once, and not before', async ({ page }) => {
    const seen = await stubLive(page);
    await page.goto('/');
    await expect(score(page)).toHaveText(SCORE, SOON);
    await setHidden(page, true);
    await setHidden(page, false);
    await page.waitForTimeout(1_000);
    expect(seen.asks).toBe(1);
    await setHidden(page, true);
    await page.clock.setFixedTime(new Date(NOW.getTime() + 20 * 60_000));
    await setHidden(page, false);
    await expect.poll(() => seen.asks, { timeout: 3_000 }).toBe(2);
  });
});
