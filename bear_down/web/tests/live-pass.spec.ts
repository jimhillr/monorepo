import { test, expect, type Page, type Route } from '@playwright/test';
import { pagesHeaders } from './pages-headers';

/**
 * Live scores with a site pass (cost decision 0005). On
 * bear-down.jimhillr.com the page gets its first scores without one
 * (first-score.spec.ts). Here the address has had its few such answers, so
 * the page runs Turnstile's invisible widget, trades its token for a pass and
 * the first scores at the live Worker's `POST /v1/live/first`, and from then
 * on reads `/v1/live/scoreboard.json` with `Authorization: Bearer`. Without a pass,
 * or when the Worker refuses it, it shows no live scores: the old open
 * address is closed. The page's own host is routed to the local dev
 * server, with the headers Cloudflare Pages sends; Turnstile and the Worker
 * are stubbed.
 */
const NOW = new Date('2026-11-29T17:00:00-05:00'); // Sunday, 4:05 and 4:25 games on.
const SITE = 'https://bear-down.jimhillr.com';
const PASS = 'v1.eyJ0ZXN0Ijp0cnVlfQ.dGFn';
const cors = { 'access-control-allow-origin': SITE };

const base = process.env.BASE_URL;
test.skip(!!base && !base.startsWith('http://localhost') && !base.startsWith('http://127.0.0.1'), 'routes the live site to a local server');

/** Serves the page's own host from the local dev server, under the deployed headers. */
async function routeSite(page: Page, baseURL: string): Promise<void> {
  await page.route(`${SITE}/**`, async (route: Route) => {
    const url = new URL(route.request().url());
    try {
      const response = await route.fetch({ url: `${baseURL}${url.pathname}${url.search}` });
      await route.fulfill({ response, headers: { ...response.headers(), ...pagesHeaders() } });
    } catch {
      // The test ended while this file was still loading.
    }
  });
  await page.route('**/api/{feedback,exposure,visit}', (route) =>
    route.fulfill({ status: 202 }),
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

/** What `POST /v1/live/first` answers with `pass`. */
const firstAnswer = (pass: string, scores: string, cards = 'Seahawks 17, 49ers 14 · Q3 4:12') =>
  JSON.stringify({ pass: { pass, expires_at: NOW.getTime() / 1000 + 900 }, cards: { '2026_12_SEA_SF': cards }, scores: JSON.parse(scores) });

/** What the stubbed Worker saw. `first` holds the passes sent to the first-score route. */
type Seen = { first: string[][]; tokens: string[]; passed: (string | null)[]; open: number };

/** `pass` answers only the minted pass, `refuse` refuses every pass, `stub` answers anyone (a local build reading a stub). */
async function stubWorker(page: Page, mode: 'pass' | 'refuse' | 'stub' = 'pass'): Promise<Seen> {
  const seen: Seen = { first: [], tokens: [], passed: [], open: 0 };
  await page.route('**/v1/live/first', async (route) => {
    const ask = JSON.parse(route.request().postData() ?? '{}');
    if (ask.token) seen.tokens.push(ask.token);
    else seen.first.push(ask.passes);
    const ok = mode === 'pass' && (!!ask.token || ask.passes.includes(PASS));
    return route.fulfill({
      status: ok ? 200 : 403, contentType: 'application/json', headers: cors,
      body: ok ? firstAnswer(PASS, scoreboard()) : '{"error":"site_only"}',
    });
  });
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
    const ok = mode === 'stub' || (mode === 'pass' && auth === `Bearer ${PASS}`);
    if (!ok) {
      return route.fulfill({ status: 403, contentType: 'application/json', headers: cors, body: '{"error":"site_only"}' });
    }
    const allow = mode === 'stub' ? { 'access-control-allow-origin': '*' } : cors;
    return route.fulfill({ status: 200, contentType: 'application/json', headers: allow, body: scoreboard() });
  });
  // The odds API (odds-api.spec.ts) has no current odds here, so the page keeps its copy.
  await page.route('**/v1/site/odds/**', (route) =>
    route.fulfill({ status: 404, contentType: 'application/json', headers: cors, body: '{"error":"not_found"}' }),
  );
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

/**
 * The app is up and has taken over from the built page, where the first
 * score shows sooner. Wait for it before moving the clock.
 */
const taken = (page: Page) => expect(page.locator('#prerender')).toHaveCount(0);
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
    // The scores and the odds open the page together and share one pass.
    expect(seen.tokens).toHaveLength(1);
    // They came with the pass, in one request.
    expect(seen.passed).toHaveLength(0);
    expect(seen.open).toBe(0);
    // The page ran under the deployed Permissions-Policy.
    const allowed = await page.evaluate(() => {
      const policy = (document as unknown as { featurePolicy: { allowsFeature(name: string): boolean } }).featurePolicy;
      return ['camera', 'microphone', 'geolocation', 'payment', 'usb'].filter((name) => policy.allowsFeature(name));
    });
    expect(allowed).toEqual([]);
  });

  test('without Turnstile the site shows no live scores and never asks the old address', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page, true);
    const seen = await stubWorker(page);
    await page.goto(`${SITE}/`);
    await expect(page.locator('li.game', { hasText: 'Seahawks at 49ers' })).toBeVisible();
    // It says why, with Turnstile's own code, once the first quick retry fails too.
    await expect(page.locator('.live-status')).toHaveText("Live scores aren't reaching this page. We keep trying. (Code: check 110200)");
    await expect(score(page)).toHaveCount(0);
    expect(seen.tokens).toHaveLength(0);
    expect(seen.passed).toHaveLength(0);
    expect(seen.open).toBe(0);
  });

  test('a check that never answers says so within seconds, and runs in a holder the browser lays out', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await page.route('https://challenges.cloudflare.com/turnstile/v0/api.js*', (route) =>
      route.fulfill({
        status: 200, contentType: 'text/javascript',
        body: "window.turnstile = { render(el, o) { window.check = { shown: el.checkVisibility(), width: el.offsetWidth, giveUp: o['unsupported-callback'] }; return 'w1'; }, remove() {} };",
      }),
    );
    await stubWorker(page);
    await page.goto(`${SITE}/`);
    const line = page.locator('.live-status');
    // Not silent before that either, after its first 2 seconds.
    await expect(line).toHaveText('Getting live scores…');
    await expect(line).toHaveText("Live scores aren't reaching this page. We keep trying. (Code: waiting check)", { timeout: 15_000 });
    const check = () => page.evaluate(() => (window as unknown as { check: { shown: boolean; width: number; giveUp(): void } }).check);
    expect(await check()).toMatchObject({ shown: true, width: 1 });
    // A browser Turnstile can't run in is told apart from one that hangs.
    await page.evaluate(() => (window as unknown as { check: { giveUp(): void } }).check.giveUp());
    await expect(line).toContainText('(Code: check unsupported)');
  });

  test('a refused pass shows no live scores', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page);
    const seen = await stubWorker(page, 'refuse');
    await page.goto(`${SITE}/`);
    await expect(page.locator('.live-status')).toHaveText("Live scores aren't reaching this page. We keep trying. (Code: pass refused)", { timeout: 15_000 });
    await expect(score(page)).toHaveCount(0);
    expect(seen.open).toBe(0);
  });

  test('a pass refused mid-game, as when the fan leaves Wi-Fi, is replaced at once', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page);
    await stubWorker(page);
    // The pass each address gets, and the scores only for the current one.
    let address = 'wifi';
    const minted: string[] = [];
    const asked: number[] = [];
    await page.route('**/v1/live/first', (route) => {
      minted.push(address);
      return route.fulfill({
        status: 200, contentType: 'application/json', headers: cors,
        body: firstAnswer(`v1.${address}.dGFn`, scoreboard()),
      });
    });
    await page.route('**/v1/pass', (route) => {
      if (route.request().method() === 'OPTIONS') return route.fallback();
      minted.push(address);
      return route.fulfill({
        status: 200, contentType: 'application/json', headers: cors,
        body: JSON.stringify({ pass: `v1.${address}.dGFn`, expires_at: NOW.getTime() / 1000 + 900 }),
      });
    });
    await page.route('**/v1/live/scoreboard.json', (route) => {
      if (route.request().method() === 'OPTIONS') return route.fallback();
      const ok = route.request().headers()['authorization'] === `Bearer v1.${address}.dGFn`;
      asked.push(ok ? 200 : 403);
      const body = address === 'wifi' ? scoreboard() : scoreboard().replace('"away_score":17', '"away_score":24');
      return route.fulfill({
        status: ok ? 200 : 403, contentType: 'application/json', headers: cors,
        body: ok ? body : '{"error":"site_only"}',
      });
    });
    await page.goto(`${SITE}/`);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    await taken(page);
    address = 'mobile';
    // The page's next ask, 15 seconds on, meets the refusal. The new score
    // comes with that same ask, not a minute later.
    await expect.poll(() => asked.includes(403), { timeout: 20_000 }).toBe(true);
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', { timeout: 3_000 });
    expect(asked).toEqual([403, 200]);
    expect(minted).toEqual(['wifi', 'mobile']);
  });

  test('back on a network it has a pass for, the page needs no check', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page);
    const seen = await stubWorker(page);
    const kept = (name: string) => ({ pass: `v1.${name}.dGFn`, expires_at: NOW.getTime() / 1000 + 3600 });
    await page.addInitScript((text) => localStorage.setItem('bear_down.pass', text), JSON.stringify([kept('home'), kept('road')]));
    let network = 'home';
    const asked: string[][] = [];
    await page.route('**/v1/live/first', (route) => {
      const { passes } = JSON.parse(route.request().postData() ?? '{}');
      asked.push(passes);
      const good = passes.includes(`v1.${network}.dGFn`);
      return route.fulfill({
        status: good ? 200 : 403, contentType: 'application/json', headers: cors,
        body: good ? firstAnswer(`v1.${network}.dGFn`, scoreboard()) : '{"error":"site_only"}',
      });
    });
    await page.route('**/v1/live/scoreboard.json', (route) => {
      if (route.request().method() === 'OPTIONS') return route.fallback();
      const ok = route.request().headers()['authorization'] === `Bearer v1.${network}.dGFn`;
      return route.fulfill({
        status: ok ? 200 : 403, contentType: 'application/json', headers: cors,
        body: ok ? scoreboard().replace('"away_score":17', '"away_score":24') : '{"error":"site_only"}',
      });
    });
    await page.goto(`${SITE}/`);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    await taken(page);
    network = 'road';
    await expect(score(page)).toHaveText('Seahawks 24, 49ers 14 · Q3 4:12', { timeout: 20_000 });
    expect(asked).toEqual([['v1.home.dGFn', 'v1.road.dGFn'], ['v1.road.dGFn']]);
    expect(seen.tokens).toHaveLength(0);
  });

  test('a later visit uses the kept pass and runs no check, until the pass is old', async ({ page, baseURL, context }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page);
    const seen = await stubWorker(page);
    await page.goto(`${SITE}/`);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(seen.tokens).toHaveLength(1);

    // A new visit in another tab, which shares no sessionStorage.
    const later = await context.newPage();
    await later.clock.setFixedTime(NOW);
    await routeSite(later, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(later);
    const again = await stubWorker(later);
    let turnstile = 0;
    later.on('request', (r) => {
      if (r.url().startsWith('https://challenges.cloudflare.com/')) turnstile += 1;
    });
    await later.goto(`${SITE}/`);
    await expect(score(later)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(again.first).toEqual([[PASS]]);
    expect(again.tokens).toHaveLength(0);
    expect(turnstile).toBe(0);

    // Within a minute of its end, it is too old to use again.
    await later.clock.setFixedTime(new Date(NOW.getTime() + 870_000));
    await later.reload();
    await expect.poll(() => again.tokens.length).toBe(1);
    await later.unrouteAll({ behavior: 'ignoreErrors' });
  });

  test('reloading over and over asks once and keeps the score', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    await stubTurnstile(page);
    const seen = await stubWorker(page);
    let odds = 0;
    await page.route('**/v1/site/odds/**', (route) => {
      if (route.request().method() === 'GET') odds += 1;
      return route.fallback();
    });
    const later = (seconds: number) => page.clock.setFixedTime(new Date(NOW.getTime() + seconds * 1000));
    await page.goto(`${SITE}/`);
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    await expect.poll(() => odds).toBe(1);
    for (let n = 1; n <= 8; n += 1) {
      await later(n);
      await page.reload();
      await taken(page);
      await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    }
    // The first visit's ask, with no pass; the reloads asked nothing.
    expect([seen.first, seen.passed]).toEqual([[[]], []]);
    expect(odds).toBe(1);
    expect(seen.tokens).toHaveLength(1);

    // The network blocks this address: the score stays, and the reloads that
    // follow don't ask again at once.
    let blocked = 0;
    for (const path of ['**/v1/live/first', '**/v1/live/scoreboard.json']) {
      await page.route(path, (route) => {
        blocked += 1;
        return route.abort();
      });
    }
    await later(16);
    await page.reload();
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    await expect.poll(() => blocked).toBe(1);
    await later(18);
    await page.reload();
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(blocked).toBe(1);

    // Too old to trust, it is not shown.
    await later(130);
    await page.reload();
    await expect.poll(() => blocked).toBeGreaterThan(1);
    await expect(score(page)).toHaveCount(0);
  });

  for (const [status, why] of [[429, 'with no calls left this minute'], [403, 'the Worker refuses']] as const) {
    test(`a kept pass ${why} is replaced at once`, async ({ page, baseURL }) => {
      await page.clock.setFixedTime(NOW);
      await routeSite(page, baseURL ?? 'http://localhost:8080');
      await stubTurnstile(page);
      await stubWorker(page);
      let minted = 0;
      let spent = false;
      await page.route('**/v1/pass', (route) => {
        if (route.request().method() === 'OPTIONS') return route.fallback();
        minted += 1;
        return route.fulfill({
          status: 200, contentType: 'application/json', headers: cors,
          body: JSON.stringify({ pass: `v1.p${minted}.dGFn`, expires_at: NOW.getTime() / 1000 + 900 }),
        });
      });
      const answered: number[] = [];
      // Newer scores after the reload, so the kept ones, Delayed by then, don't pass for them.
      const fresh = () => (spent ? scoreboard().replace('21:59:52Z', '22:00:55Z') : scoreboard());
      await page.route('**/v1/live/first', (route) => {
        const ask = JSON.parse(route.request().postData() ?? '{}');
        if (!ask.token && spent) {
          answered.push(status);
          return route.fulfill({ status, contentType: 'application/json', headers: cors, body: '{}' });
        }
        if (!ask.token) return route.fallback(); // Refused: past the address's few.
        minted += 1;
        return route.fulfill({ status: 200, contentType: 'application/json', headers: cors, body: firstAnswer(`v1.p${minted}.dGFn`, fresh()) });
      });
      for (const path of ['**/v1/live/scoreboard.json', '**/v1/site/odds/**']) {
        await page.route(path, (route) => {
          if (route.request().method() === 'OPTIONS') return route.fallback();
          const first = route.request().headers()['authorization'] === 'Bearer v1.p1.dGFn';
          if (spent && first) {
            answered.push(status);
            return route.fulfill({ status, contentType: 'application/json', headers: cors, body: '{}' });
          }
          if (!path.includes('scoreboard')) return route.fallback();
          return route.fulfill({ status: 200, contentType: 'application/json', headers: cors, body: fresh() });
        });
      }
      await page.goto(`${SITE}/`);
      await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
      await taken(page);
      expect(minted).toBe(1);
      spent = true;
      // Past the scores and odds the tab kept, so the page asks as it opens.
      await page.clock.setFixedTime(new Date(NOW.getTime() + 61_000));
      await page.reload();
      // Within the first ask, not after the minute a "slow down" waits.
      await expect.poll(() => minted, { timeout: 10_000 }).toBe(2);
      await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12', { timeout: 10_000 });
      // The page's first ask, the scores and the odds each met it at most once.
      expect(answered.length).toBeGreaterThan(0);
      expect(answered.length).toBeLessThanOrEqual(3);
      await expect(page.getByText("Couldn't check for newer odds")).toHaveCount(0);
    });
  }

  test('other hosts ask the gated address with no Turnstile and no pass', async ({ page, baseURL }) => {
    await page.clock.setFixedTime(NOW);
    await routeSite(page, baseURL ?? 'http://localhost:8080');
    let turnstile = 0;
    await page.route('https://challenges.cloudflare.com/**', (route) => {
      turnstile += 1;
      return route.abort();
    });
    const seen = await stubWorker(page, 'stub');
    await page.goto('/');
    await expect(score(page)).toHaveText('Seahawks 17, 49ers 14 · Q3 4:12');
    expect(turnstile).toBe(0);
    expect(seen.tokens).toHaveLength(0);
    expect(seen.passed[0]).toBeNull();
    expect(seen.open).toBe(0);
  });
});
