import { test, expect, type Page, type Route } from '@playwright/test';
import { pagesHeaders } from './pages-headers';

/**
 * The first score waits for nothing optional (PERF-304, BEAR-015):
 * `public/first-score.js` asks our own API for it as the page opens, in one
 * request, and writes it into the built page. These hold back everything
 * else, the app, the telemetry and the visitor check too (cost decision
 * 0007), and the score still has to be there.
 * The page's own host is routed to the dev server; Turnstile and the live
 * Worker are stubbed.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00'); // Sunday, 4:05 and 4:25 games on.
const SITE = 'https://bear-down.jimhillr.com';
const FIRST = '**/v1/live/first';
const SCORE = 'Seahawks 17, 49ers 14 · Q3 4:12';
const cors = { 'access-control-allow-origin': SITE };
const preflight = { ...cors, 'access-control-allow-headers': 'Content-Type, Authorization', 'access-control-allow-methods': 'GET, HEAD, POST' };
const GAME = '2026_12_SEA_SF';

const base = process.env.BASE_URL;
test.skip(!!base && !base.startsWith('http://localhost') && !base.startsWith('http://127.0.0.1'), 'routes the live site to a local server');

const scores = {
  format: 'bear-down-live/1', state: 'live', source: 'balldontlie', fetched_at: '2026-11-29T21:59:52Z',
  next_poll_seconds: 15,
  games: [{
    id: GAME, state: 'in_progress', kickoff: '2026-11-29T21:25:00Z', away: 'SEA', home: 'SF',
    away_score: 17, home_score: 14, period: 3, clock: '4:12', possession: '',
    changed_at: '2026-11-29T21:59:00Z', final_check: 'unchecked',
  }],
};
const pass = (name: string) => ({ pass: `v1.${name}.dGFn`, expires_at: NOW.getTime() / 1000 + 3600 });
const answer = (name: string) => ({ pass: pass(name), cards: { [GAME]: SCORE }, scores });

type Ask = { passes?: string[]; token?: string; unchecked?: boolean };
/** What left the page, in order, what it asked our first-score route, and the passes its later reads sent. */
type Seen = { asks: Ask[]; sent: string[]; preflights: number; reads: string[] };
const TURNSTILE = 'https://challenges.cloudflare.com/**';

/**
 * The network the browser is on: only its pass is good. Its address still has
 * first scores without a pass unless `spent`.
 */
async function open(page: Page, baseURL: string | undefined, network: string, spent = false): Promise<Seen> {
  const seen: Seen = { asks: [], sent: [], preflights: 0, reads: [] };
  await page.clock.setFixedTime(NOW);
  await page.route(`${SITE}/**`, async (route: Route) => {
    const url = new URL(route.request().url());
    try {
      const response = await route.fetch({ url: `${baseURL ?? 'http://localhost:8080'}${url.pathname}${url.search}` });
      await route.fulfill({ response, headers: { ...response.headers(), ...pagesHeaders() } });
    } catch {
      // The test ended while this file was still loading.
    }
  });
  await page.route('**/api/{feedback,exposure,visit}', (route) => {
    seen.sent.push(new URL(route.request().url()).pathname);
    return route.fulfill({ status: 202 });
  });
  await page.route('**/v1/site/odds/**', (route) =>
    route.fulfill({ status: 404, contentType: 'application/json', headers: cors, body: '{"error":"not_found"}' }),
  );
  await page.route('**/v1/pass', (route) =>
    route.request().method() === 'OPTIONS'
      ? route.fulfill({ status: 204, headers: preflight })
      : route.fulfill({ status: 200, contentType: 'application/json', headers: cors, body: JSON.stringify(pass(network)) }),
  );
  await page.route('**/v1/live/scoreboard.json', (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: preflight });
    const sent = route.request().headers()['authorization'] ?? '';
    seen.reads.push(sent);
    const good = sent === `Bearer ${pass(network).pass}`;
    return route.fulfill({
      status: good ? 200 : 403, contentType: 'application/json', headers: cors,
      body: JSON.stringify(good ? { ...scores, games: [{ ...scores.games[0], away_score: 24 }] } : { error: 'site_only' }),
    });
  });
  await page.route(TURNSTILE, (route) => {
    seen.sent.push('turnstile');
    return route.fulfill({
      status: 200, contentType: 'text/javascript',
      body: "window.turnstile = { render(el, o) { setTimeout(() => o.callback('token-' + o.action), 0); return 'w1'; }, remove() {} };",
    });
  });
  await page.route(FIRST, (route) => {
    if (route.request().method() === 'OPTIONS') {
      seen.preflights += 1;
      return route.fulfill({ status: 204, headers: cors });
    }
    const ask: Ask = JSON.parse(route.request().postData() ?? '{}');
    seen.asks.push(ask);
    seen.sent.push('first');
    const good = ask.token !== undefined || (ask.passes ?? []).includes(pass(network).pass);
    const unchecked = !good && !spent && ask.unchecked === true;
    const { pass: kept, ...rest } = answer(network);
    return route.fulfill({
      status: good || unchecked ? 200 : 403, contentType: 'application/json', headers: cors,
      body: JSON.stringify(good ? { pass: kept, ...rest } : unchecked ? rest : { error: 'site_only' }),
    });
  });
  return seen;
}

const keep = (page: Page, value: unknown) =>
  page.addInitScript((text) => {
    if (!localStorage.getItem('bear_down.pass')) localStorage.setItem('bear_down.pass', text);
  }, JSON.stringify(value));
const score = (page: Page, root = '') => page.locator(`${root} li.game[data-game="${GAME}"] .live-score`);
const never = (page: Page, pattern: string) => page.route(pattern, () => {});

/** Holds back requests for `pattern` until the returned function is called. */
async function hold(page: Page, pattern: string) {
  let release = () => {};
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(pattern, async (route) => {
    await held;
    await route.fallback();
  });
  return () => release();
}

test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: 'ignoreErrors' });
});

test.describe('The first score', { tag: ['@perf', '@req:BEAR-015'] }, () => {
  test('shows while the app and the telemetry never arrive, for one request', async ({ page, baseURL }) => {
    const seen = await open(page, baseURL, 'home');
    await keep(page, [pass('home')]);
    await never(page, '**/*.wasm');
    await never(page, '**/api/**');
    await page.goto(`${SITE}/`, { waitUntil: 'commit' });
    await expect(score(page, '#prerender')).toHaveText(SCORE);
    await expect(score(page, '#prerender')).toHaveClass('ds-num live-score on');
    await expect(page.locator('#prerender .live-status')).toHaveText('Live scores updated 8 seconds ago, from BALLDONTLIE.');
    // No visitor check, no asking for permission first, nothing else at all.
    expect(seen.asks).toEqual([{ passes: [pass('home').pass], unchecked: true }]);
    expect(seen.sent).toEqual(['first']);
    expect(seen.preflights).toBe(0);
  });

  test('comes before any telemetry, which is still sent', async ({ page, baseURL }) => {
    const seen = await open(page, baseURL, 'home');
    await keep(page, [pass('home')]);
    const answerScores = await hold(page, FIRST);
    await page.goto(`${SITE}/`);
    // The app is up and the score is not: nothing is counted yet.
    await expect(page.locator('#main .ds-masthead')).toBeAttached();
    await page.waitForTimeout(1_000);
    expect(seen.sent).toEqual([]);
    answerScores();
    await expect(score(page, '#main')).toHaveText(SCORE);
    await expect.poll(() => seen.sent).toContain('/api/visit');
    expect(seen.sent[0]).toBe('first');
    // The app took the answer over and asked nothing again.
    expect(seen.asks).toHaveLength(1);
  });

  test('stays put as the app takes it over', async ({ page, baseURL }) => {
    await open(page, baseURL, 'home');
    await keep(page, [pass('home')]);
    const releaseApp = await hold(page, '**/*.wasm');
    await page.goto(`${SITE}/?arm=a`, { waitUntil: 'commit' });
    await expect(score(page, '#prerender')).toHaveText(SCORE);
    await page.evaluate(() => document.fonts.ready);
    // Within the list of games: once a game is on, the app also adds what the
    // scores would settle above the list, and "What if…" lower on the card.
    const place = () =>
      page.evaluate(() =>
        ['.live-status', '.live-score', '.games ol > li:nth-child(1) .game-name'].map((selector) => {
          const found = document.querySelector(selector);
          const box = found?.getBoundingClientRect();
          const list = document.querySelector('.games')?.getBoundingClientRect();
          return box && list && [selector, found?.className, found?.getAttribute('role'), Math.round(box.x), Math.round(box.y - list.y), Math.round(box.height)];
        }),
      );
    const before = await place();
    const words = await page.locator('.live-status, .live-score').allTextContents();
    releaseApp();
    await expect(page.locator('#prerender')).toHaveCount(0);
    await expect(score(page, '#main')).toHaveText(SCORE);
    expect(await place()).toEqual(before);
    expect(await page.locator('.live-status, .live-score').allTextContents()).toEqual(words);
  });

  test('uses the pass kept from this network, with no visitor check', async ({ page, baseURL }) => {
    const seen = await open(page, baseURL, 'road');
    await keep(page, [pass('home'), pass('road')]);
    await page.goto(`${SITE}/`);
    await expect(score(page, '#main')).toHaveText(SCORE);
    expect(seen.sent).not.toContain('turnstile');
    // The one that worked goes first next time; the other stays for home.
    const kept = await page.evaluate(() => JSON.parse(localStorage.getItem('bear_down.pass') ?? '[]'));
    expect(kept).toEqual([pass('road'), pass('home')]);
  });

  test('on a first visit needs no visitor check, before the app or after', async ({ page, baseURL }) => {
    const seen = await open(page, baseURL, 'home');
    // Turnstile's script never arrives.
    await never(page, TURNSTILE);
    const releaseApp = await hold(page, '**/*.wasm');
    let checks = 0;
    page.on('request', (request) => {
      if (request.url().startsWith('https://challenges.cloudflare.com/')) checks += 1;
    });
    await page.goto(`${SITE}/`, { waitUntil: 'commit' });
    await expect(score(page, '#prerender')).toHaveText(SCORE);
    expect(seen.asks).toEqual([{ passes: [], unchecked: true }]);
    expect(seen.preflights).toBe(0);
    // The check waits for the app, whose start it would slow.
    await page.waitForTimeout(1_000);
    expect(checks).toBe(0);
    releaseApp();
    await expect(score(page, '#main')).toHaveText(SCORE);
    await expect.poll(() => checks).toBe(1);
    await expect(score(page, '#main')).toHaveText(SCORE);
    expect(seen.asks).toHaveLength(1);
  });

  test('on a new network needs no visitor check, whatever passes the browser keeps', async ({ page, baseURL }) => {
    const seen = await open(page, baseURL, 'cafe');
    await keep(page, [pass('home')]);
    await never(page, TURNSTILE);
    await never(page, '**/*.wasm');
    await page.goto(`${SITE}/`, { waitUntil: 'commit' });
    await expect(score(page, '#prerender')).toHaveText(SCORE);
    expect(seen.asks).toEqual([{ passes: [pass('home').pass], unchecked: true }]);
  });

  test('is followed by reads with a pass from the check that ran behind it', async ({ page, baseURL }) => {
    test.setTimeout(60_000);
    const seen = await open(page, baseURL, 'home');
    await page.goto(`${SITE}/`);
    await expect(score(page, '#main')).toHaveText(SCORE);
    // The next read is due 15 seconds on, and never goes without a pass.
    await expect(score(page, '#main')).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', { timeout: 25_000 });
    expect(seen.reads).toEqual([`Bearer ${pass('home').pass}`]);
    expect(seen.asks).toHaveLength(1);
    expect(seen.sent.filter((what) => what === 'turnstile')).toHaveLength(1);
  });

  test('ages out and says why when the check behind it fails', async ({ page, baseURL }) => {
    test.setTimeout(90_000);
    const seen = await open(page, baseURL, 'home');
    await page.route(TURNSTILE, (route) =>
      route.fulfill({
        status: 200, contentType: 'text/javascript',
        body: "window.turnstile = { render(el, o) { setTimeout(() => o['error-callback']('110200'), 0); return 'w1'; }, remove() {} };",
      }),
    );
    await page.goto(`${SITE}/`);
    await expect(score(page, '#main')).toHaveText(SCORE);
    const line = page.locator('#main .live-status');
    await page.clock.setFixedTime(new Date(NOW.getTime() + 40_000));
    // The page looks at the clock every 5 seconds.
    await expect(line).toHaveText('Delayed Live scores updated 48 seconds ago, from BALLDONTLIE.', { timeout: 10_000 });
    await expect(score(page, '#main')).toBeVisible();
    // Two reads have failed by then, 15 seconds apart.
    await page.waitForTimeout(32_000);
    await page.clock.setFixedTime(new Date(NOW.getTime() + 130_000));
    await expect(line).toHaveText("Live scores aren't reaching this page. We keep trying. (Code: check 110200)", { timeout: 10_000 });
    await expect(score(page, '#main')).toHaveCount(0);
    expect(seen.reads).toEqual([]);
  });

  test('past the address\'s few needs the check, and the app runs no second one', async ({ page, baseURL }) => {
    const seen = await open(page, baseURL, 'home', true);
    const releaseApp = await hold(page, '**/*.wasm');
    await page.goto(`${SITE}/`, { waitUntil: 'commit' });
    await expect(score(page, '#prerender')).toHaveText(SCORE);
    expect(seen.asks).toEqual([{ passes: [], unchecked: true }, { token: 'token-api-pass' }]);
    releaseApp();
    await expect(score(page, '#main')).toHaveText(SCORE);
    expect(seen.sent.filter((what) => what === 'turnstile')).toHaveLength(1);
  });

  test('a page with no game on runs no check before the app, even past the few', async ({ page, baseURL }) => {
    const seen = await open(page, baseURL, 'home', true);
    await page.clock.setFixedTime(new Date('2026-11-28T10:00:00-05:00'));
    await never(page, '**/*.wasm');
    await page.goto(`${SITE}/`, { waitUntil: 'domcontentloaded' });
    await page.waitForTimeout(1_000);
    expect(seen.sent).toEqual(['first']);
  });

  test('a row of the schedule shows it too', async ({ page, baseURL }) => {
    await open(page, baseURL, 'home');
    await keep(page, [pass('home')]);
    await never(page, '**/*.wasm');
    const { readFileSync } = await import('node:fs');
    const { join } = await import('node:path');
    const index = await (await page.request.get(`${baseURL ?? 'http://localhost:8080'}/`)).text();
    const schedule = readFileSync(join(__dirname, 'fixtures', 'prerender', 'schedule.html'), 'utf8');
    const html = index.replace(
      /<!-- prerender:start -->[\s\S]*<!-- prerender:end -->/,
      () => `<!-- prerender:start -->\n${schedule}<!-- prerender:end -->`,
    );
    await page.route(`${SITE}/schedule`, (route) => route.fulfill({ status: 200, contentType: 'text/html', body: html }));
    await page.goto(`${SITE}/schedule`, { waitUntil: 'commit' });
    const row = page.locator(`#prerender li.week-game[data-game="${GAME}"]`);
    await expect(row.locator('.teams')).toHaveText('Seahawks 17, 49ers 14');
    await expect(row.locator('.week-time')).toHaveText('Q3 4:12');
    await expect(page.locator('#prerender .live-status')).toHaveText('Live scores updated 8 seconds ago, from BALLDONTLIE.');
  });

  /**
   * PERF-302: a quarter of the processor, and a link of 1.6 Mbps and 150 ms.
   * Chromium doesn't slow requests a test answers, so `slowLink` does: each
   * file waits its turn on the link, and the app's download, at the size we
   * ship, is on it too.
   */
  for (const visit of ['first visit', 'back again']) {
    test(`shows within 2.5 seconds on a slow phone, ${visit}`, async ({ page, baseURL, browserName }) => {
      test.skip(browserName !== 'chromium', 'slows the processor through Chromium');
      await open(page, baseURL, 'home');
      if (visit === 'back again') await keep(page, [pass('home')]);
      await slowLink(page, baseURL ?? 'http://localhost:8080');
      const phone = await page.context().newCDPSession(page);
      await phone.send('Emulation.setCPUThrottlingRate', { rate: 4 });
      const from = Date.now();
      await page.goto(`${SITE}/`, { waitUntil: 'commit' });
      await score(page, '#prerender').waitFor({ timeout: 20_000 });
      const at = Date.now() - from;
      test.info().annotations.push({ type: 'first score, ms', description: String(Math.round(at)) });
      console.log(`first score on a slow phone, ${visit}: ${Math.round(at)} ms`);
      expect(at).toBeLessThan(2_500);
    });
  }
});

const TRIP_MS = 150;
const BYTES_PER_MS = 200; // 1.6 Mbps
/** The app as we ship it, compressed (2026-12-29). */
const APP_BYTES = 560_000;

/** Answers the page's files, and our API, as fast as a weak phone gets them. */
async function slowLink(page: Page, baseURL: string): Promise<void> {
  const { gzipSync } = await import('node:zlib');
  const { setTimeout: sleep } = await import('node:timers/promises');
  let free = 0;
  // One trip to ask, then the bytes in turn. A first request to a server
  // needs three more trips: its name, the connection and the encryption.
  const met = new Set<string>();
  const arrives = async (server: string, bytes: number) => {
    const setup = met.has(server) ? 0 : 3 * TRIP_MS;
    met.add(server);
    const now = Date.now();
    free = Math.max(free, now + setup + TRIP_MS) + bytes / BYTES_PER_MS;
    await sleep(free - now);
  };
  await page.route(`${SITE}/**`, async (route) => {
    const url = new URL(route.request().url());
    try {
      if (url.pathname.endsWith('.wasm')) {
        await arrives('site', APP_BYTES);
        return await route.abort();
      }
      const response = await route.fetch({ url: `${baseURL}${url.pathname}${url.search}` });
      const body = await response.body();
      await arrives('site', url.pathname.endsWith('.woff2') ? body.length : gzipSync(body).length);
      await route.fulfill({ response, body, headers: { ...response.headers(), ...pagesHeaders() } });
    } catch {
      // The test ended while this file was still loading.
    }
  });
  await page.route(FIRST, async (route) => {
    // The API's connection opens beside the page's own (`preconnect`), so its
    // small answer doesn't queue behind the app.
    await sleep(4 * TRIP_MS);
    await route.fallback();
  });
}
