import { expect, test, type Page, type Request } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * Nothing a learner types or draws leaves the device (SPRK-006): the app
 * loads only from its own site, and no request carries the learner's name
 * or a tracing. Progress is kept in the browser (src/progress.rs).
 */

type Point = { x: number; y: number; type?: string };

/**
 * Hosts only `dx serve` itself asks for: its dev-build toast loads the Inter
 * font from Google Fonts. The release build has no toast, and the live
 * site's Content-Security-Policy allows only its own origin (the
 * connects-only-to-itself-live eval), so the app never reaches them.
 */
const DEV_SERVER_ONLY = new Set(['fonts.googleapis.com', 'fonts.gstatic.com']);

/** A name unlikely to appear in any file name or asset. */
const NAME = 'Zephyrina';

/** Traces the letter on show along its demonstration and presses ✓. */
async function traceRight(page: Page): Promise<void> {
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  for (const p of path) {
    await page.mouse.move(box.x + p.x, box.y + p.y);
    if (p.type === 'start') await page.mouse.down();
    if (p.type === 'end') await page.mouse.up();
  }
  await page.getByRole('button', { name: 'Done' }).click();
}

test('a learner\'s name and tracings never leave the device @smoke @req:SPRK-006 @eval:no-request-leaves-the-site', async ({ page, baseURL }) => {
  const site = new URL(baseURL!).host;
  const requests: Request[] = [];
  page.on('request', (request) => requests.push(request));

  await page.goto('/');
  await saveSettings(page, { student: NAME, sequence: 'b, c, hi' });
  await page.getByRole('link', { name: 'Begin' }).click();
  await page.getByRole('button', { name: 'Start' }).click();
  await traceRight(page);
  await expect(page.getByText('Great job!')).toBeVisible();
  await page.reload();
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.locator('main b')).toHaveText('c');

  expect(requests.length).toBeGreaterThan(0);
  for (const request of requests) {
    const url = new URL(request.url());
    if (url.protocol === 'data:' || url.protocol === 'blob:') continue;
    expect(request.url(), 'the request names the learner').not.toContain(NAME);
    if (DEV_SERVER_ONLY.has(url.host)) continue;
    expect(url.host, request.url()).toBe(site);
    expect(request.postData() ?? '', 'the request carries the learner\'s name').not.toContain(NAME);
  }
  const cookies = await page.context().cookies();
  expect(cookies, 'the app sets no cookies').toEqual([]);
});

test('every script on the page is the app\'s own, so no analytics beacon is injected @smoke @req:SPRK-006 @eval:no-request-leaves-the-site', async ({ page, baseURL }) => {
  // Cloudflare Web Analytics would add a static.cloudflareinsights.com
  // beacon to the HTML. The CSP would block it, so no request would show
  // it; this looks at the page itself.
  const site = new URL(baseURL!).origin;
  for (const path of ['/', '/letter', '/word']) {
    await page.goto(path);
    await expect(page.getByRole('button', { name: /This device\s*Guest/ })).toBeVisible();
    const sources = await page.locator('script[src]').evaluateAll((scripts) =>
      scripts.map((s) => (s as HTMLScriptElement).src),
    );
    for (const src of sources) {
      expect(new URL(src).origin, `${path} loads a script from elsewhere`).toBe(site);
    }
  }
});

for (const check of ['points', 'curves', 'compare']) {
  test(`with the ${check} check, the learner's name and tracings still stay on the device @req:SPRK-006 @eval:no-request-leaves-the-site`, async ({ page, baseURL }) => {
    const site = new URL(baseURL!).host;
    const requests: Request[] = [];
    page.on('request', (request) => requests.push(request));

    await page.goto('/letter');
    await saveSettings(page, { student: NAME, sequence: 'c', check });
    await page.getByRole('button', { name: 'Start' }).click();
    await trace(page);
    await expect(page.getByText('Great job!').or(page.getByText('You are ready for the next level!'))).toBeVisible();

    for (const request of requests) {
      const url = new URL(request.url());
      if (url.protocol === 'data:' || url.protocol === 'blob:') continue;
      expect(request.url(), 'the request names the learner').not.toContain(NAME);
      expect(request.url(), 'the request names the mode').not.toContain(check);
      if (DEV_SERVER_ONLY.has(url.host)) continue;
      expect(url.host, request.url()).toBe(site);
      expect(request.postData() ?? '', 'the request carries the learner\'s name').not.toContain(NAME);
    }
  });
}
