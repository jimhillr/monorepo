import { test, expect, type Page, type Route } from '@playwright/test';

/**
 * The page reads the odds API (Bear Down decision 0019 point 6). It shows
 * the build's copy (`rooting.json`, and the prerender) at first paint, then
 * reads `/v1/site/odds/<team>.json` from the live Worker with its site pass and
 * swaps in the API's guide when its inputs key is newer. When the API
 * doesn't answer it keeps the copy and says how old it is. The page's own
 * host is routed to the local dev server; Turnstile and the Worker are
 * stubbed.
 */
const SITE = 'https://bear-down.jimhillr.com';
const PASS = 'v1.eyJ0ZXN0Ijp0cnVlfQ.dGFn';
const cors = { 'access-control-allow-origin': SITE };
const NEW_KEY = 'b'.repeat(32);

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
  await page.route('**/api/{feedback,exposure,visit}', (route) =>
    route.fulfill({ status: 202 }),
  );
  await page.route('https://challenges.cloudflare.com/turnstile/v0/api.js*', (route) =>
    route.fulfill({
      status: 200,
      contentType: 'text/javascript',
      body: `window.turnstile = { render(el, o) { setTimeout(() => o.callback('token'), 0); return 'w1'; }, remove() {} };`,
    }),
  );
}

/** The odds API's answer: a guide, or a status with no guide. */
type Answer = { guide: object } | { status: number };

/** Stubs the live Worker: a pass for anyone, the scoreboard empty, and `answer` for the odds. */
async function stubWorker(page: Page, answer: Answer): Promise<(string | null)[]> {
  const passed: (string | null)[] = [];
  const preflight = { ...cors, 'access-control-allow-headers': 'Content-Type, Authorization', 'access-control-allow-methods': 'GET, HEAD, POST' };
  // No first score either: the app gets the pass itself.
  await page.route('**/v1/live/first', (route) => route.fulfill({ status: 403, headers: cors }));
  await page.route('**/v1/pass', (route) =>
    route.request().method() === 'OPTIONS'
      ? route.fulfill({ status: 204, headers: preflight })
      : route.fulfill({
        status: 200, contentType: 'application/json', headers: cors,
        body: JSON.stringify({ pass: PASS, expires_at: Date.now() / 1000 + 900 }),
      }),
  );
  await page.route('**/v1/live/scoreboard.json', (route) =>
    route.request().method() === 'OPTIONS'
      ? route.fulfill({ status: 204, headers: preflight })
      : route.fulfill({ status: 503, headers: cors }),
  );
  await page.route('**/v1/site/odds/**', (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: preflight });
    passed.push(route.request().headers()['authorization'] ?? null);
    if ('status' in answer) {
      return route.fulfill({ status: answer.status, contentType: 'application/json', headers: cors, body: '{"error":"odds_unavailable"}' });
    }
    return route.fulfill({ status: 200, contentType: 'application/json', headers: { ...cors, etag: `"${NEW_KEY}"` }, body: JSON.stringify(answer.guide) });
  });
  return passed;
}

/** The build's copy of the Bears' guide, as the dev server serves it. */
async function copy(page: Page, baseURL: string): Promise<Record<string, unknown>> {
  const response = await page.request.get(`${baseURL}/rooting.json`);
  return (await response.json()) as Record<string, unknown>;
}

/** A UTC time as the page says it, like a kickoff: "Wed, Dec 23 · 1:34 PM ET" (`kickoff::moment_label`). */
function eastern(at: string): string {
  const said = (options: Intl.DateTimeFormatOptions) =>
    new Intl.DateTimeFormat('en-US', { timeZone: 'America/New_York', ...options }).format(new Date(at));
  const day = said({ weekday: 'short', month: 'short', day: 'numeric' });
  // Newer ICU data puts a narrow no-break space before AM and PM.
  return `${day} · ${said({ hour: 'numeric', minute: '2-digit' }).replace(/\s/, ' ')} ET`;
}

/** The guide's text without the line that says when it was computed. */
async function guideText(page: Page): Promise<string> {
  const text = await page.locator('main').innerText();
  return text.replace(/Updated [^\n]* ET/, '').replace(/Couldn't check for newer odds[^\n]*/, '').replace(/\n\s*\n/g, '\n').trim();
}

test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: 'ignoreErrors' });
});

const updated = (page: Page) => page.locator('.footer-more');

test.describe('Odds from the API', { tag: '@req:BEAR-008' }, () => {
  test('the site swaps in a newer computation from the API with its pass', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const guide = { ...(await copy(page, base)), inputs: NEW_KEY, generated_at: '2099-01-01T12:00:00Z', simulations: 123456 };
    await routeSite(page, base);
    const passed = await stubWorker(page, { guide });
    await page.goto(`${SITE}/`);
    await expect(updated(page).locator('summary')).toHaveText('Updated Thu, Jan 1 · 7:00 AM ET');
    await expect(updated(page)).toContainText('From 123456 simulated seasons.');
    expect(passed[0]).toBe(`Bearer ${PASS}`);
    await expect(page.locator('.odds-stale')).toHaveCount(0);
  });

  test('renders the same guide from the API as from the copy', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const original = await copy(page, base);
    await routeSite(page, base);
    await stubWorker(page, { status: 503 });
    await page.goto(`${SITE}/?arm=a`);
    await expect(page.locator('.odds-stale')).toBeVisible();
    const fromCopy = await guideText(page);
    // As a new tab would, start without the answer this one kept (src/kept.rs).
    await page.evaluate(() => sessionStorage.clear());

    await page.unrouteAll({ behavior: 'ignoreErrors' });
    await routeSite(page, base);
    await stubWorker(page, { guide: { ...original, inputs: NEW_KEY, generated_at: '2099-01-01T12:00:00Z' } });
    await page.goto(`${SITE}/?arm=a`);
    await expect(updated(page)).toContainText('Thu, Jan 1 · 7:00 AM ET');
    expect(await guideText(page)).toBe(fromCopy);
  });

  test('a failing API keeps the copy and says how old it is', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const original = await copy(page, base);
    const at = String(original.generated_at);
    await routeSite(page, base);
    await stubWorker(page, { status: 503 });
    await page.goto(`${SITE}/`);
    const when = eastern(at);
    await expect(page.locator('.odds-stale')).toContainText(`Couldn't check for newer odds. These are from ${when},`);
    await expect(updated(page)).toContainText(`Updated ${when}`);
  });

  test('a provisional guide says it counts a final the official results lack', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const guide = {
      ...(await copy(page, base)),
      inputs: NEW_KEY,
      generated_at: '2099-01-01T12:00:00Z',
      provisional: ['2099_15_GB_CHI'],
    };
    await routeSite(page, base);
    await stubWorker(page, { guide });
    await page.goto(`${SITE}/`);
    await expect(updated(page).locator('summary')).toHaveText('Updated Thu, Jan 1 · 7:00 AM ET');
    await expect(page.locator('.odds-stale')).toHaveText(
      "These odds include a final score from live scores that the official results don't have yet.",
    );
  });

  test('the same key keeps the copy and says nothing', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const original = await copy(page, base);
    await routeSite(page, base);
    const passed = await stubWorker(page, { guide: { ...original, simulations: 7 } });
    await page.goto(`${SITE}/`);
    await expect.poll(() => passed.length).toBeGreaterThan(0);
    await page.waitForTimeout(500);
    await expect(updated(page)).not.toContainText('From 7 simulated');
    await expect(page.locator('.odds-stale')).toHaveCount(0);
  });

  test('other hosts never ask the odds API', async ({ page }) => {
    let asked = 0;
    await page.route('**/v1/site/odds/**', (route) => {
      asked += 1;
      return route.abort();
    });
    await page.route('**/api/{feedback,exposure,visit}', (route) =>
      route.fulfill({ status: 202 }),
    );
    await page.goto('/');
    await expect(updated(page)).toBeVisible();
    await page.waitForTimeout(500);
    expect(asked).toBe(0);
    await expect(page.locator('.odds-stale')).toHaveCount(0);
  });
});

/**
 * Moves the page's clock on by `step` until the page has `asked`. The page
 * sets its next timer only after the last one has run, so on a busy machine
 * one jump can pass before the timer it was meant for exists. It stops at
 * the ask, because the page gives an answer 10 seconds of the same clock.
 */
async function stepClock(page: Page, step: string, asked: () => boolean): Promise<void> {
  await expect(async () => {
    if (!asked()) await page.clock.fastForward(step);
    expect(asked()).toBe(true);
  }).toPass({ intervals: [250], timeout: 15_000 });
}

/** The state of the one live game in the scores the page has taken in and kept (`src/kept.rs`). */
async function keptState(page: Page): Promise<string | undefined> {
  const kept = await page.evaluate(() => sessionStorage.getItem('bear_down.scores'));
  return kept?.match(/"state":"(in_progress|final)"/)?.[1];
}

/**
 * A tab left open through a Sunday: a game going final on the live feed
 * reads the odds API again a few minutes later and swaps the newer guide in
 * where the fan is (`odds::Refresh`). The page's clock is Playwright's, so
 * the minutes pass at once.
 */
test.describe('Odds refresh while the page is open', { tag: '@req:BEAR-008' }, () => {
  test('a final in the live feed brings a newer key in, in place', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const original = await copy(page, base);
    let odds: object = original;
    let reads = 0;
    let state = 'in_progress';
    let served = '';
    await page.clock.install();
    await routeSite(page, base);
    const preflight = { ...cors, 'access-control-allow-headers': 'Content-Type, Authorization', 'access-control-allow-methods': 'GET, HEAD, POST' };
    // No first score either: the app gets the pass itself.
    await page.route('**/v1/live/first', (route) => route.fulfill({ status: 403, headers: cors }));
    await page.route('**/v1/pass', (route) =>
      route.request().method() === 'OPTIONS'
        ? route.fulfill({ status: 204, headers: preflight })
        : route.fulfill({
          status: 200, contentType: 'application/json', headers: cors,
          body: JSON.stringify({ pass: PASS, expires_at: Date.now() / 1000 + 3600 }),
        }),
    );
    await page.route('**/v1/live/scoreboard.json', (route) => {
      if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: preflight });
      served = state;
      return route.fulfill({
        status: 200, contentType: 'application/json', headers: cors,
        body: JSON.stringify({
          format: 'bear-down-live/1', state: 'live', source: 'balldontlie',
          fetched_at: new Date().toISOString().replace(/\.\d+Z$/, 'Z'), next_poll_seconds: 15,
          games: [{
            id: '2099_01_SEA_SF', state, away: 'SEA', home: 'SF', away_score: 17, home_score: 14,
            period: 4, clock: state === 'final' ? '' : '2:00', possession: '', final_check: 'unchecked',
          }],
        }),
      });
    });
    await page.route('**/v1/site/odds/**', (route) => {
      if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: preflight });
      reads += 1;
      return route.fulfill({ status: 200, contentType: 'application/json', headers: cors, body: JSON.stringify(odds) });
    });

    await page.goto(`${SITE}/?arm=a`);
    const at = String(original.generated_at);
    await expect(updated(page).locator('summary')).toHaveText(`Updated ${eastern(at)}`);
    await expect.poll(() => reads).toBe(1);
    // The page must know the game was on: one already final when it opens
    // starts no read.
    await expect.poll(() => keptState(page), { timeout: 15_000 }).toBe('in_progress');
    const openingReads = reads;
    expect(openingReads).toBe(1);
    // The game goes final; the computation it starts writes a new key.
    state = 'final';
    odds = { ...original, inputs: NEW_KEY, generated_at: '2099-01-01T12:00:00Z' };
    await stepClock(page, '00:16', () => served === 'final');
    await expect.poll(() => keptState(page), { timeout: 15_000 }).toBe('final');
    await page.clock.fastForward('00:06');
    // The fan has scrolled down the guide.
    await page.evaluate(() => window.scrollTo(0, 600));
    const scrolled = await page.evaluate(() => window.scrollY);
    // Not at once: the computation takes a minute or two.
    await page.clock.fastForward('01:00');
    expect(reads).toBe(openingReads);

    await page.clock.fastForward('02:10');
    await stepClock(page, '00:06', () => reads > openingReads);
    expect(reads).toBe(openingReads + 1);
    await expect(updated(page).locator('summary')).toHaveText('Updated Thu, Jan 1 · 7:00 AM ET');
    await expect(page.locator('.odds-stale')).toHaveCount(0);
    expect(await page.evaluate(() => window.scrollY)).toBe(scrolled);

    // The key changed, so the page stops asking until the next final.
    await page.clock.fastForward('10:00');
    await page.clock.fastForward('00:06');
    expect(reads).toBe(openingReads + 1);
  });
});
