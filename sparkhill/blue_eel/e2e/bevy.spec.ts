import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page, type Request } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * The practice-screen mode's `bevy` choice (src/bevy_js.rs): the practice
 * screen drawn by the Bevy build, fetched from /bevy/ on Blue Eel's own
 * site, with the canvas standing in when it can't run. The dev server
 * (`mise run dev`) has no Bevy build, so there these tests check the
 * stand-in; with the build in public/bevy (`mise run bevy`) or on the live
 * site, they check Bevy itself.
 */

/** A name unlikely to appear in any file name or asset. */
const NAME = 'Zephyrina';

/**
 * Bevy draws with WebGL2; headless Chromium has it only through
 * SwiftShader (blue_eel_bevy/CONTRIBUTING.md).
 */
test.use({
  launchOptions: {
    executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined,
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
  },
});

/** Whether this site serves the Bevy build. */
async function bevyServed(page: Page): Promise<boolean> {
  const response = await page.request.get('/bevy/game.js');
  return response.ok() && (response.headers()['content-type'] ?? '').includes('javascript');
}

/** The Bevy loader's state once it has settled: `ready` or `failed`. */
async function settled(page: Page): Promise<string> {
  await expect
    .poll(() => page.evaluate(() => (window as any).eelBevy?.state()), { timeout: 30_000 })
    .toMatch(/^(ready|failed)$/);
  return page.evaluate(() => (window as any).eelBevy.state());
}

test('with the Bevy screen, the learner\'s name and tracings still stay on the device @req:SPRK-006 @eval:no-request-leaves-the-site', async ({ page, baseURL }) => {
  const site = new URL(baseURL!).host;
  const requests: Request[] = [];
  page.on('request', (request) => requests.push(request));

  await page.goto('/letter');
  await saveSettings(page, { student: NAME, sequence: 'c', screen: 'bevy' });
  await page.getByRole('button', { name: 'Start' }).click();
  await settled(page);
  await trace(page);
  await expect(page.getByText('Great job!').or(page.getByText('You are ready for the next level!'))).toBeVisible();

  for (const request of requests) {
    const url = new URL(request.url());
    if (url.protocol === 'data:' || url.protocol === 'blob:') continue;
    expect(request.url(), 'the request names the learner').not.toContain(NAME);
    if (url.host === 'fonts.googleapis.com' || url.host === 'fonts.gstatic.com') continue; // dx serve's toast
    expect(url.host, request.url()).toBe(site);
    expect(request.postData() ?? '', 'the request carries the learner\'s name').not.toContain(NAME);
  }
});

test('without the Bevy mode, nothing of Bevy is fetched @req:SPRK-013', async ({ page }) => {
  const fetched: string[] = [];
  page.on('request', (request) => fetched.push(new URL(request.url()).pathname));
  await page.goto('/letter');
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
  expect(fetched.filter((path) => path.startsWith('/bevy/'))).toEqual([]);
  expect(await page.evaluate(() => (window as any).eelBevy)).toBeUndefined();
});

test('when the Bevy build can\'t load, the canvas draws instead @req:SPRK-006', async ({ page }) => {
  await page.route('**/bevy/**', (route) => route.abort());
  await page.goto('/letter');
  await saveSettings(page, { sequence: 'c', screen: 'bevy' });
  await page.getByRole('button', { name: 'Start' }).click();
  expect(await settled(page)).toBe('failed');
  await expect(page.locator('canvas[data-eel-bevy]')).toHaveCount(0);
  await expect(page.locator('canvas#eel-canvas')).not.toHaveAttribute('data-eel-bevy');
  await trace(page);
  await expect(page.getByText('Great job!').or(page.getByText('You are ready for the next level!'))).toBeVisible();
});

test('no serious accessibility problem with the Bevy screen @req:SPRK-007 @eval:no-serious-axe-findings', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { screen: 'bevy' });
  await page.getByRole('button', { name: 'Start' }).click();
  await settled(page);
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
  const results = await new AxeBuilder({ page }).disableRules(['meta-viewport']).analyze();
  const bad = results.violations
    .filter((v) => v.impact === 'serious' || v.impact === 'critical')
    .map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(' ')).join(', ')}`);
  expect(bad).toEqual([]);
});

test('Bevy draws the practice screen when its build is served', async ({ page }) => {
  test.skip(!(await bevyServed(page)), 'no Bevy build here; `mise run bevy` puts one in public/bevy');
  await page.goto('/letter');
  await saveSettings(page, { sequence: 'o', check: 'curves', screen: 'bevy' });
  await page.getByRole('button', { name: 'Start' }).click();
  expect(await settled(page)).toBe('ready');
  // Bevy's canvas has taken the page canvas's place.
  await expect(page.locator('canvas#eel-canvas')).toHaveAttribute('data-eel-bevy', '');
  await expect(page.locator('canvas#eel-canvas')).toHaveAttribute('aria-label', 'Writing area');
  // A backwards o misses, with the curves check's words, then a right one passes.
  await page.waitForFunction(() => (window as any)._eelAnimDone === true);
  await trace(page, { backwards: true });
  await expect(page.getByText('Start at the other end!')).toBeVisible();
  await trace(page, { again: true });
  await expect(page.getByText('Great job!').or(page.getByText('You are ready for the next level!'))).toBeVisible();
});
