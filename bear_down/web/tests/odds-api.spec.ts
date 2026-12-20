import { test, expect, type Page, type Route } from '@playwright/test';

/**
 * The page reads the odds API (Bear Down decision 0019 point 6). It shows
 * the build's copy (`rooting.json`, and the prerender) at first paint, then
 * reads `/v1/odds/<team>.json` from the live Worker with its site pass and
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
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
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
  await page.route('**/v1/odds/**', (route) => {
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

/** The guide's text without the line that says when it was computed. */
async function guideText(page: Page): Promise<string> {
  const text = await page.locator('main').innerText();
  return text.replace(/Updated \d{4}-\d{2}-\d{2} \d{2}:\d{2} UTC/, '').replace(/Couldn't check for newer odds[^\n]*/, '').replace(/\n\s*\n/g, '\n').trim();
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
    await expect(updated(page).locator('summary')).toHaveText('Updated 2099-01-01 12:00 UTC');
    await expect(updated(page)).toContainText('From 123456 simulated seasons.');
    expect(passed[0]).toBe(`Bearer ${PASS}`);
    await expect(page.locator('.odds-stale')).toHaveCount(0);
  });

  test('renders the same guide from the API as from the copy', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const original = await copy(page, base);
    await routeSite(page, base);
    await stubWorker(page, { status: 503 });
    // One arm for both loads: without consent it is picked per load.
    await page.goto(`${SITE}/?arm=a`);
    await expect(page.locator('.odds-stale')).toBeVisible();
    const fromCopy = await guideText(page);

    await page.unrouteAll({ behavior: 'ignoreErrors' });
    await routeSite(page, base);
    await stubWorker(page, { guide: { ...original, inputs: NEW_KEY, generated_at: '2099-01-01T12:00:00Z' } });
    await page.goto(`${SITE}/?arm=a`);
    await expect(updated(page)).toContainText('2099-01-01 12:00 UTC');
    expect(await guideText(page)).toBe(fromCopy);
  });

  test('a failing API keeps the copy and says how old it is', async ({ page, baseURL }) => {
    const base = baseURL ?? 'http://localhost:8080';
    const original = await copy(page, base);
    const at = String(original.generated_at);
    await routeSite(page, base);
    await stubWorker(page, { status: 503 });
    await page.goto(`${SITE}/`);
    const when = `${at.slice(0, 10)} ${at.slice(11, 16)} UTC`;
    await expect(page.locator('.odds-stale')).toContainText(`Couldn't check for newer odds. These are from ${when},`);
    await expect(updated(page)).toContainText(`Updated ${when}`);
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
    await page.route('**/v1/odds/**', (route) => {
      asked += 1;
      return route.abort();
    });
    await page.route('**/jimhillr-telemetry.*/event', (route) =>
      route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
    );
    await page.goto('/');
    await expect(updated(page)).toBeVisible();
    await page.waitForTimeout(500);
    expect(asked).toBe(0);
    await expect(page.locator('.odds-stale')).toHaveCount(0);
  });
});
