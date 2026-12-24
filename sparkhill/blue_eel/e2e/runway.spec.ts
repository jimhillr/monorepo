import { expect, test, type Page, type Request } from './csp';
import { openLab, signInAsExpert } from './expert';

/**
 * The runway bar across the top of every page (src/health.rs, design_system
 * decision 0004): it shows how Blue Eel is doing, opens a short explainer,
 * and tracks no one (DEG-106, SPRK-006). It asks only GET /v1/health on Blue
 * Eel's own API, once, and stores nothing. It is off for everyone
 * (RUNWAY_BAR), so the tests that see it sign in as the admin with the
 * runway_bar flag on for them.
 */

const strip = (page: Page) => page.getByRole('button', { name: /^Blue Eel health/ });
const bar = (page: Page) => page.locator('#main .ds-runway');

const HEALTH = 'https://api.blue-eel.jimhillr.com/v1/health';
const isHealth = (request: Request) => new URL(request.url()).pathname.includes('health');

/** Answers GET /v1/health as the Worker does (../../blue_eel_manage_worker/src/health.rs), or with `status` and no level. */
async function health(page: Page, level: string, money: string, capacity: string, status = 200): Promise<void> {
  await page.route(HEALTH, (route) => {
    const headers = {
      'access-control-allow-origin': route.request().headers().origin ?? '*',
      'access-control-allow-headers': 'authorization, content-type',
    };
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers });
    if (status !== 200) return route.fulfill({ status, headers, json: { error: 'try again in a minute' } });
    const json = { level, mode: 'normal', money: { level: money }, capacity: [{ level: capacity }], as_of: '2026-12-24T02:40:00Z' };
    return route.fulfill({ headers, json });
  });
}

/** Opens Blue Eel as the admin, previewing the bar. */
async function preview(page: Page): Promise<void> {
  await page.goto('/');
  await signInAsExpert(page, { admin: true, runwayBar: true });
  await expect(strip(page)).toBeVisible();
}

/** Everything the browser keeps for Blue Eel. */
const kept = (page: Page) =>
  page.evaluate(() => ({ local: { ...localStorage }, session: { ...sessionStorage }, cookies: document.cookie }));

test('previewing the bar asks Blue Eel\'s own API once and stores nothing @req:SPRK-006', async ({ page }) => {
  await health(page, 'critical', 'critical', 'unknown');
  const requests: Request[] = [];
  page.on('request', (request) => requests.push(request));
  // Not the CORS preflight, which the browser asks by itself.
  const asks = () => requests.filter((r) => isHealth(r) && r.method() !== 'OPTIONS');
  await page.goto('/');
  await expect(page.locator('.actor-chip')).toBeVisible();
  expect(asks()).toEqual([]);
  await signInAsExpert(page, { admin: true, runwayBar: true });
  await expect(strip(page)).toBeVisible();
  await expect(bar(page)).toHaveAttribute('data-level', 'critical');
  await page.waitForLoadState('networkidle');
  const before = await kept(page);

  // Opening it, reading it and closing it asks for nothing more.
  const asked = requests.length;
  await strip(page).click();
  await expect(page.getByRole('link', { name: 'Where the money goes' })).toBeVisible();
  await page.getByRole('button', { name: 'Close' }).click();
  await expect(page.getByRole('link', { name: 'Where the money goes' })).toHaveCount(0);
  expect(requests.slice(asked).map((r) => r.url())).toEqual([]);

  expect(asks()).toHaveLength(1);
  const [ask] = asks();
  expect(ask.url()).toBe(HEALTH);
  expect(ask.method()).toBe('GET');
  expect(ask.postData()).toBeNull();
  const headers = await ask.allHeaders();
  expect(headers.cookie).toBeUndefined();
  expect(headers.referer).toBeUndefined();
  // The sign-in is what lets Blue Eel's own pages in; the answer is the same for everyone.
  expect(headers.authorization).toBe('Bearer token-1');
  expect(await kept(page)).toEqual(before);
});

for (const { name, state, level, label, says, color } of [
  { name: 'red for money', state: ['critical', 'critical', 'good'], level: 'critical', label: 'Paid for by its maker', says: 'its maker pays the difference for now', color: 'rgb(208, 43, 32)' },
  { name: 'red for capacity', state: ['critical', 'good', 'critical'], level: 'critical', label: 'May stop soon', says: 'may stop for a while soon', color: 'rgb(208, 43, 32)' },
  { name: 'yellow', state: ['watch', 'good', 'watch'], level: 'watch', label: 'Running low', says: 'running low on its free hosting', color: 'rgb(194, 106, 0)' },
  { name: 'green', state: ['good', 'good', 'good'], level: 'good', label: 'Running well', says: 'running well', color: 'rgb(43, 138, 62)' },
]) {
  test(`the strip is ${name} when the API says so`, async ({ page }) => {
    await health(page, state[0], state[1], state[2]);
    await preview(page);
    await expect(bar(page)).toHaveAttribute('data-level', level);
    await expect(strip(page)).toHaveAccessibleName(`Blue Eel health: ${label}. What this means`);
    await expect(strip(page)).toHaveCSS('border-top-color', color);
    await strip(page).click();
    await expect(page.locator('.ds-runway-note')).toContainText(says);
    await page.keyboard.press('Escape');
    await expect(page.locator('.ds-runway-note')).toHaveCount(0);
  });
}

test('when the API fails the strip is gray and says only that Blue Eel is free', async ({ page }) => {
  await health(page, 'critical', 'critical', 'good', 503);
  await preview(page);
  await strip(page).click();
  await expect(bar(page)).toHaveAttribute('data-level', 'unknown');
  await expect(page.locator('.ds-runway-note p')).toHaveText(['Blue Eel is free and stays free.']);
});

for (const contrast of ['no-preference', 'more'] as const) {
  for (const screen of [{ width: 390, height: 844 }, { width: 844, height: 390 }, { width: 1280, height: 800 }]) {
    test(`the strip leaves the header and the practice page their room at ${screen.width} by ${screen.height}, contrast ${contrast} @req:SPRK-007`, async ({ page }) => {
      await page.emulateMedia({ contrast });
      await page.setViewportSize(screen);
      await preview(page);
      await (await openLab(page)).getByRole('button', { name: 'Save and try it' }).click();
      await page.getByRole('button', { name: 'Start' }).click();
      await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
      const at = await page.evaluate(() => {
        const box = (s: string) => document.querySelector(`#main ${s}`)!.getBoundingClientRect();
        const doc = document.scrollingElement!;
        return {
          strip: box('.ds-runway-bar').toJSON(),
          chip: box('.actor-chip').toJSON(),
          header: box('header').toJSON(),
          main: box('main').toJSON(),
          canvas: box('#eel-canvas').toJSON(),
          words: getComputedStyle(document.querySelector('#main .ds-runway-label')!).display,
          scrolls: doc.scrollHeight > window.innerHeight || doc.scrollWidth > window.innerWidth,
        };
      });
      expect(at.strip.top).toBe(0);
      expect(at.strip.left).toBe(0);
      expect(at.strip.width).toBe(screen.width);
      // The strip's press area is the top 12 px, or the whole of a tall one.
      const pressEnds = Math.max(12, at.strip.bottom);
      expect(at.chip.top).toBeGreaterThanOrEqual(pressEnds - 0.5);
      expect(at.main.top).toBeCloseTo(at.header.bottom, 0);
      expect(at.strip.height).toBeCloseTo(contrast === 'more' ? 44 : 4, 0);
      expect(at.words).toBe(contrast === 'more' ? 'inline-block' : 'none');
      expect(at.scrolls, 'the practice page scrolls').toBe(false);
      expect(at.canvas.height).toBeGreaterThanOrEqual(250);
    });
  }
}

test('the money page opens in the app, so nothing kept in memory is lost', async ({ page }) => {
  await preview(page);
  await page.evaluate(() => ((window as any).sameLoad = true));
  await strip(page).click();
  await page.getByRole('link', { name: 'Where the money goes' }).click();
  await expect(page).toHaveURL(/\/money$/);
  await expect(page.getByRole('heading', { level: 1, name: 'Where the money goes' })).toBeVisible();
  await expect(page.locator('.ds-runway-note')).toHaveCount(0);
  expect(await page.evaluate(() => (window as any).sameLoad)).toBe(true);
});

test('nobody signed out sees the runway bar or asks how Blue Eel is doing @smoke @req:SPRK-006 @eval:no-request-leaves-the-site', async ({ page }) => {
  const health: string[] = [];
  page.on('request', (request) => {
    if (isHealth(request)) health.push(request.url());
  });
  for (const path of ['/', '/letter', '/money']) {
    await page.goto(path);
    await expect(page.locator('.actor-chip')).toBeVisible();
    await page.waitForLoadState('networkidle');
    await expect(page.locator('.ds-runway')).toHaveCount(0);
    await expect(page.locator('[data-runway]')).toHaveCount(0);
    // The header is its plain 56 px, with no gap where the strip was.
    expect((await page.locator('#main header.app-header').boundingBox())!.height).toBeCloseTo(56, 0);
  }
  expect(health).toEqual([]);
});
