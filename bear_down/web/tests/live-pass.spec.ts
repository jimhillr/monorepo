import { test, expect, type Page, type Route } from '@playwright/test';

/**
 * Live scores with a site pass (cost decision 0005). On
 * bear-down.jimhillr.com the page runs Turnstile's invisible widget, trades
 * its token for a pass at the live Worker's `POST /v1/pass`, and reads
 * `/v1/live/scoreboard.json` with `Authorization: Bearer`. When it can't
 * get a pass, or the Worker refuses it, it falls back to the old open
 * address while that stays open. The page's own host is routed to the
 * local dev server; Turnstile and the Worker are stubbed.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00'); // Sunday, 4:05 and 4:25 games on.
const SITE = 'https://bear-down.jimhillr.com';
const PASS = 'v1.eyJ0ZXN0Ijp0cnVlfQ.dGFn';
const cors = { 'access-control-allow-origin': SITE };

const base = process.env.BASE_URL;
test.skip(!!base && !base.startsWith('http://localhost') && !base.startsWith('http://127.0.0.1'), 'routes the live site to a local server');

/** Serves the page's own host from the local dev server. */
async function routeSite(page: Page, baseURL: string): Promise<void> {
  await page.route(`${SITE}/**`, async (route: Route) => {
    const url = new URL(route.request().url());
    try {
      const response = await route.fetch({ url: `${baseURL}${url.pathname}${url.search}` });
      await route.fulfill({ response });
    } catch {
      // The test ended while this file was still loading.
    }
  });
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
}

/** A fake Turnstile that answers a token, or fails when `fail` is set. */
async function stubTurnstile(page: Page, fail = false): Promise<void> {
  const body = `window.turnstile = {
    render(el, o) {
      setTimeout(() => ${fail ? "o['error-callback']('110200')" : "o.callback('turnstile-token-' + o.action + '-' + o.sitekey)"}, 0);
      return 'w1';
    },
    remove() {},
  };`;
  await page.route('https://challenges.cloudflare.com/turnstile/v0/api.js*', (route) =>
    route.fulfill({ status: 200, contentType: 'text/javascript', body }),
  );
}

function scoreboard(): string {
  return JSON.stringify({
    format: 'bear-down-live/1', state: 'live', source: 'balldontlie', fetched_at: '2026-11-29T21:59:52Z',
    next_poll_seconds: 15,
    games: [{
      id: '2026_12_SEA_SF', state: 'in_progress', kickoff: '2026-11-29T21:25:00Z', away: 'SEA', home: 'SF',
      away_score: 17, home_score: 14, period: 3, clock: '4:12', possession: '',
      changed_at: '2026-11-29T21:59:00Z', final_check: 'unchecked',
    }],
  });
}

/** What the stubbed Worker saw. */
type Seen = { tokens: string[]; passed: (string | null)[]; open: number };

async function stubWorker(page: Page, refusePass = false): Promise<Seen> {
  const seen: Seen = { tokens: [], passed: [], open: 0 };
  await page.route('**/v1/pass', async (route) => {
    if (route.request().method() === 'OPTIONS') {
      return route.fulfill({ status: 204, headers: { ...cors, 'access-control-allow-headers': 'Content-Type, Authorization', 'access-control-allow-methods': 'GET, HEAD, POST' } });
    }
    seen.tokens.push(JSON.parse(route.request().postData() ?? '{}').token);
    return route.fulfill({
      status: 200, contentType: 'application/json', headers: cors,
      body: JSON.stringify({ pass: PASS, expires_at: NOW.getTime() / 1000 + 900 }),
    });
  });
  await page.route('**/v1/live/scoreboard.json', async (route) => {
    if (route.request().method() === 'OPTIONS') {
      return route.fulfill({ status: 204, headers: { ...cors, 'access-control-allow-headers': 'Content-Type, Authorization', 'access-control-allow-methods': 'GET, HEAD, POST' } });
    }
    const auth = route.request().headers()['authorization'] ?? null;
    seen.passed.push(auth);
    if (refusePass || auth !== `Bearer ${PASS}`) {
      return route.fulfill({ status: 403, contentType: 'application/json', headers: cors, body: '{"error":"site_only"}' });
    }
    return route.fulfill({ status: 200, contentType: 'application/json', headers: cors, body: scoreboard() });
  });
  await page.route('**/live/scoreboard.json', async (route) => {
    if (new URL(route.request().url()).pathname.startsWith('/v1/')) return route.fallback();
    seen.open += 1;
    return route.fulfill({ status: 200, contentType: 'application/json', headers: { 'access-control-allow-origin': '*' }, body: scoreboard() });
  });
  return seen;
}

// Stop routing the site before the page closes, so a route.fetch still in
// flight doesn't fail the run after its test has ended.
test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: 'ignoreErrors' });
});

const score = (page: Page) => page.locator('li.game', { hasText: 'Seahawks at 49ers' }).locator('.live-score');

test.describe('Live scores with a site pass', { tag: '@req:BEAR-015' }, () => {
  test('the site reads scores with a pass from Turnstile', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page);
    const seen = await stubWorker(page);
    await page.goto(`${SITE}/`);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(seen.tokens[0]).toBe('turnstile-token-api-pass-0x4AAAAAAGuA2jodMc4VC_w8');
    expect(seen.passed).toContain(`Bearer ${PASS}`);
    expect(seen.open).toBe(0);
  });

  test('without Turnstile the site falls back to the open address', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page, true);
    const seen = await stubWorker(page);
    await page.goto(`${SITE}/`);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(seen.tokens).toHaveLength(0);
    expect(seen.open).toBeGreaterThan(0);
  });

  test('a refused pass falls back to the open address', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page);
    const seen = await stubWorker(page, true);
    await page.goto(`${SITE}/`);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(seen.passed[0]).toBe(`Bearer ${PASS}`);
    expect(seen.open).toBeGreaterThan(0);
  });

  test('other hosts read the open address with no Turnstile', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    let turnstile = 0;
    await page.route('https://challenges.cloudflare.com/**', (route) => {
      turnstile += 1;
      return route.abort();
    });
    const seen = await stubWorker(page);
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(turnstile).toBe(0);
    expect(seen.tokens).toHaveLength(0);
    expect(seen.open).toBeGreaterThan(0);
  });
});
