import type { WebSocketRoute } from '@playwright/test';
import { test, expect, type Page } from './app';

/**
 * Pushed live scores (BEAR-015, `src/live_socket.rs`): when the live file
 * offers push, the page opens one WebSocket and stops asking. Dropped
 * sockets come back after a random wait, a socket that keeps failing leaves
 * the page asking as before, and a hidden tab closes its own. The live
 * Worker is stubbed.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00'); // Sunday, 4:05 and 4:25 games on.
const SOON = { timeout: 8_000 };

/** A live file fetched 8 seconds before the page's clock, as the Worker stamps each one. */
async function file(page: Page, away: number, push?: string, state = 'live'): Promise<string> {
  const now = await page.evaluate(() => Date.now());
  const fetched = new Date(now - 8_000).toISOString();
  return JSON.stringify({
    format: 'bear-down-live/1', state, source: 'balldontlie', fetched_at: fetched,
    next_poll_seconds: state === 'live' ? 15 : 3600, push,
    games: [{
      id: '2026_12_SEA_SF', state: state === 'live' ? 'in_progress' : 'final', kickoff: '2026-11-29T21:25:00Z',
      away: 'SEA', home: 'SF', away_score: away, home_score: 14, period: 3, clock: '4:12', possession: '',
      changed_at: '2026-11-29T21:59:00Z', final_check: 'unchecked',
    }],
  });
}

type Seen = { asks: number; sockets: WebSocketRoute[]; sent: number; closedByPage: number };

/** Asking answers 17 points and `offer`; a socket pushes 24, or is refused while `refuse` says so. */
async function stubLive(page: Page, offer?: string, refuse: () => boolean = () => false): Promise<Seen> {
  const seen: Seen = { asks: 0, sockets: [], sent: 0, closedByPage: 0 };
  await page.route('**/api/{feedback,exposure,visit}', (route) =>
    route.fulfill({ status: 202 }),
  );
  await page.route('**/v1/live/scoreboard.json', async (route) => {
    seen.asks += 1;
    return route.fulfill({
      status: 200, contentType: 'application/json', headers: { 'access-control-allow-origin': '*' }, body: await file(page, 17, offer),
    });
  });
  await page.routeWebSocket('**/v1/live/socket', (ws) => {
    seen.sockets.push(ws);
    ws.onMessage(() => { seen.sent += 1; });
    ws.onClose(() => { seen.closedByPage += 1; });
    if (refuse()) void ws.close({ code: 1011 });
    else void file(page, 24, offer).then((body) => ws.send(body));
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

test.describe('Pushed live scores', { tag: '@req:BEAR-015' }, () => {
  test.beforeEach(async ({ page }) => {
    // Time runs on from here, and a test can move it.
    await page.clock.install({ time: NOW });
  });

  test('a file that offers push opens one socket, and the page stops asking', async ({ page }) => {
    const seen = await stubLive(page, 'on');
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', SOON);
    seen.sockets[0].send(await file(page, 31, 'on'));
    await expect(score(page)).toHaveText('Seahawks 31, 49ers 14 · Q3 4:12', { timeout: 2_000 });
    await page.clock.runFor(20_000);
    expect(seen.asks).toBe(1);
    expect(seen.sockets).toHaveLength(1);
    expect(seen.sent).toBe(0);
  });

  test('push on trial is only for a page that asks for it', async ({ page }) => {
    const seen = await stubLive(page, 'try');
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12', SOON);
    await page.clock.runFor(16_000);
    await expect.poll(() => seen.asks).toBeGreaterThan(1);
    expect(seen.sockets).toHaveLength(0);
    await page.goto('/?push=on');
    // The tab kept the last score, so its first ask waits its turn (src/kept.rs).
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12', SOON);
    await page.clock.runFor(16_000);
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', SOON);
    expect(seen.sockets).toHaveLength(1);
  });

  test('a deploy that drops the socket is followed by a new one, not at once', async ({ page }) => {
    const seen = await stubLive(page, 'on');
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', SOON);
    await page.clock.pauseAt((await page.evaluate(() => Date.now())) + 1_000);
    expect(seen.sockets).toHaveLength(1);
    await seen.sockets[0].close({ code: 1012 });
    await page.clock.runFor(900);
    expect(seen.sockets).toHaveLength(1);
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12');
    await page.clock.runFor(10_000);
    await expect.poll(() => seen.sockets.length).toBe(2);
  });

  test('a socket that fails twice leaves the page asking', async ({ page }) => {
    const seen = await stubLive(page, 'on', () => true);
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12', SOON);
    for (let i = 0; i < 24; i += 1) {
      await page.clock.runFor(5_000);
      await page.waitForTimeout(50);
    }
    expect(seen.sockets).toHaveLength(2);
    // Two minutes at one ask every 15 seconds, give or take the retries.
    expect(seen.asks).toBeGreaterThan(5);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
  });

  test('a tab left hidden closes its socket, and asks when it is back', async ({ page }) => {
    const seen = await stubLive(page, 'on');
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', SOON);
    await setHidden(page, true);
    await page.clock.runFor(10_000);
    expect(seen.closedByPage).toBe(0);
    await page.clock.runFor(30_000);
    await expect.poll(() => seen.closedByPage).toBe(1);
    expect(seen.asks).toBe(1);
    await setHidden(page, false);
    await expect.poll(() => seen.asks).toBe(2);
    await expect.poll(() => seen.sockets.length).toBe(2);
  });

  test('once the games are over the page closes the socket and asks hourly', async ({ page }) => {
    const seen = await stubLive(page, 'on');
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', SOON);
    seen.sockets[0].send(await file(page, 27, undefined, 'idle'));
    await expect(score(page)).toHaveText('Seahawks 27, 49ers 14 · Final', SOON);
    await expect.poll(() => seen.closedByPage).toBe(1);
    await page.clock.runFor(60_000);
    expect(seen.asks).toBe(1);
    expect(seen.sockets).toHaveLength(1);
  });
});
