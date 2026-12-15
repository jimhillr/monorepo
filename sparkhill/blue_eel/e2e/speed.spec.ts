import { expect, test, type Page, type TestInfo } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * SPRK-013: Blue Eel is quick on a mid-range phone. Each budget warns until
 * WARN_UNTIL and fails after it (PERF-603: new budgets warn for a week, so
 * a noisy runner is caught before it blocks anyone).
 */
const WARN_UNTIL = Date.parse('2026-12-15T00:00:00Z');

/** Holds `ms` to `budget`: a warning on the test until `warnUntil`, then a failure. */
function withinBudget(info: TestInfo, what: string, value: number, budget: number, unit: string, warnUntil = WARN_UNTIL) {
  info.annotations.push({ type: 'measured', description: `${what}: ${Math.round(value)} ${unit} (budget ${budget})` });
  if (value <= budget) return;
  if (Date.now() < warnUntil) {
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
    // The first paint is prerendered at release (src/prerender.rs); `dx
    // serve` has none, so only a built site (BASE_URL) is timed.
    test.skip(!process.env.BASE_URL, 'times the prerendered, deployed build only');
    await slowPhone(page);
    await page.addInitScript(() => {
      (window as any).__lcp = 0;
      new PerformanceObserver((list) => {
        for (const entry of list.getEntries()) (window as any).__lcp = entry.startTime;
      }).observe({ type: 'largest-contentful-paint', buffered: true });
    });
    // Not waiting for load: the first paint (WEB-306) doesn't wait for
    // the wasm.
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

/** The time from the tap on ✓ to the answer on screen, from the app's own marks. */
async function checkTime(page: Page): Promise<number> {
  await expect
    .poll(() => page.evaluate(() => performance.getEntriesByName('eel-check', 'measure').length))
    .toBeGreaterThan(0);
  return page.evaluate(() => {
    const all = performance.getEntriesByName('eel-check', 'measure');
    const last = all[all.length - 1].duration;
    performance.clearMeasures('eel-check');
    return last;
  });
}

// The check is Rust in the wasm, so only the deployed (optimized) build
// gives its real time; against the CI dev build the times are recorded but
// not held. A word costs the most, since every letter is checked.
for (const [what, address, slow, budget] of [
  ['a letter', '/letter?practice=b', false, 150],
  ['a word', '/word?practice=have', false, 150],
  ['a letter on a slow phone', '/letter?practice=b', true, 300],
  ['a word on a slow phone', '/word?practice=have', true, 300],
] as const) {
  test(`a tracing of ${what} is answered within ${budget} ms of tapping ✓ @perf @smoke @req:SPRK-013 @eval:tracing-answered-in-time`, async ({ page }, info) => {
    await page.goto(address);
    await page.getByRole('button', { name: 'Start' }).click();
    if (slow) {
      const cdp = await page.context().newCDPSession(page);
      await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
    }
    await trace(page);
    await expect(page.getByText('Great job!')).toBeVisible();
    const ms = await checkTime(page);
    expect(ms, 'the app measured the check').toBeGreaterThan(0);
    if (process.env.BASE_URL) {
      withinBudget(info, `answer to ${what}`, ms, budget, 'ms');
    } else {
      info.annotations.push({ type: 'measured', description: `answer to ${what}: ${Math.round(ms)} ms (held only on the deployed build)` });
    }
  });
}

// Live feedback (the live-feedback mode, SPRK-012) judges every pen move
// against every point of the demonstration, so its cost grows with the
// word. Held on any build: it is plain JavaScript in src/canvas_js.rs, the
// same in CI's dev build as on the deployed site. The 95th percentile, as
// the first few moves (before the JIT warms up) and a garbage collection
// can take a few ms whatever the word. Half a frame at 120 Hz leaves the
// rest of the frame for drawing; past it, a distance field (a small grid
// of distances to the letter) would replace the search. On 2026-12-15,
// "handwriting" (890 points) at 4x slowdown took 0.7 ms at the 95th
// percentile and 2.4 ms at worst.
const LIVE_WARN_UNTIL = Date.parse('2026-12-22T00:00:00Z');
const LONG_WORD = 'handwriting';

test(`live feedback judges pen moves on "${LONG_WORD}" within 4 ms on a slow phone @perf @req:SPRK-013 @req:SPRK-012 @eval:live-feedback-keeps-up`, async ({ page }, info) => {
  test.setTimeout(120_000);
  await page.goto('/word');
  await saveSettings(page, { student: 'Expert', sequence: LONG_WORD, live: 'on' });
  await page.getByRole('button', { name: 'Start' }).click();
  const cdp = await page.context().newCDPSession(page);
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 4 });
  await trace(page, { done: false });
  const points = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath().length as number);
  const times = await page.evaluate(() => (window as any).eelCanvas.liveTimesMs() as number[]);
  expect(times.length, 'live feedback judged the pen moves').toBeGreaterThan(points / 2);
  const sorted = [...times].sort((a, b) => a - b);
  const p95 = sorted[Math.floor(sorted.length * 0.95)];
  info.annotations.push({
    type: 'measured',
    description: `"${LONG_WORD}": ${points} points, ${times.length} moves, 95th percentile ${p95.toFixed(2)} ms, worst ${sorted[sorted.length - 1].toFixed(2)} ms`,
  });
  withinBudget(info, `95th percentile live judgement on "${LONG_WORD}"`, p95, 4, 'ms', LIVE_WARN_UNTIL);
});
