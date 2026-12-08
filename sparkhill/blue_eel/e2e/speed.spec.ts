import { expect, test, type Page, type TestInfo } from '@playwright/test';

/**
 * SPRK-013: Blue Eel is quick on a mid-range phone. Each budget warns until
 * WARN_UNTIL and fails after it (PERF-603: new budgets warn for a week, so
 * a noisy runner is caught before it blocks anyone).
 */
const WARN_UNTIL = Date.parse('2026-12-15T00:00:00Z');

/** Holds `ms` to `budget`: a warning on the test until WARN_UNTIL, then a failure. */
function withinBudget(info: TestInfo, what: string, value: number, budget: number, unit: string) {
  info.annotations.push({ type: 'measured', description: `${what}: ${Math.round(value)} ${unit} (budget ${budget})` });
  if (value <= budget) return;
  if (Date.now() < WARN_UNTIL) {
    info.annotations.push({ type: 'warning', description: `${what} over budget: ${Math.round(value)} > ${budget} ${unit}` });
    return;
  }
  expect(value, `${what} (${unit})`).toBeLessThanOrEqual(budget);
}

/** Lighthouse's mobile settings (PERF-302): 4x CPU, 1.6 Mbps down, 150 ms. */
async function slowPhone(page: Page) {
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Network.enable');
  await cdp.send('Network.emulateNetworkConditions', {
    offline: false,
    latency: 150,
    downloadThroughput: 1.6e6 / 8,
    uploadThroughput: 750e3 / 8,
  });
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
}

for (const path of ['/', '/letter']) {
  test(`${path} paints its content within 2.5 s on a slow phone @perf @smoke @req:SPRK-013 @eval:first-paint-in-time`, async ({ page }, info) => {
    await slowPhone(page);
    await page.addInitScript(() => {
      (window as any).__lcp = 0;
      new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) (window as any).__lcp = entry.startTime;
      }).observe({ type: 'largest-contentful-paint', buffered: true });
    });
    // Not waiting for load: under the dev server the wasm is unoptimized
    // and takes minutes on a slow network, and the first paint (WEB-306)
    // doesn't wait for it.
    await page.goto(path, { waitUntil: 'commit' });
    await expect(page.locator('#first-paint header, #main header').first()).toBeVisible({ timeout: 30_000 });
    // The app's own page is no larger than the first paint's copy, so the
    // largest paint doesn't move when it takes over.
    await page.waitForTimeout(1000);
    const lcp = await page.evaluate(() => (window as any).__lcp as number);
    expect(lcp, 'a largest contentful paint was recorded').toBeGreaterThan(0);
    withinBudget(info, `largest contentful paint of ${path}`, lcp, 2500, 'ms');
  });
}

test('a first visit downloads at most 600 KB of JavaScript and wasm @perf @smoke @req:SPRK-013 @eval:first-load-weight', async ({ page }, info) => {
  // The dev server's build is unoptimized and uncompressed; only the
  // deployed one (BASE_URL, after deploy) is what learners download.
  test.skip(!process.env.BASE_URL, 'weighs the deployed build only');
  const responses: Promise<number>[] = [];
  page.on('response', (response) => {
    if (/\.(js|wasm)(\?|$)/.test(response.url())) {
      responses.push(response.request().sizes().then((sizes) => sizes.responseBodySize));
    }
  });
  await page.goto('/');
  await expect(page.locator('#main header')).toBeVisible({ timeout: 60_000 });
  await page.waitForLoadState('networkidle');
  const bytes = (await Promise.all(responses)).reduce((sum, size) => sum + size, 0);
  expect(bytes, 'the bundle was downloaded').toBeGreaterThan(0);
  withinBudget(info, 'JavaScript and wasm on a first visit', bytes / 1024, 600, 'KB');
});
