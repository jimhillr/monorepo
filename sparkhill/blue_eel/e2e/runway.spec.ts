import { expect, test } from './csp';

/**
 * The runway bar is behind its flag, off for everyone (RUNWAY_BAR in
 * src/health.rs; Jim, 2026-12-23): no page shows it, before or after the app
 * starts, and nothing asks for its /health.json.
 */
test('no page shows the runway bar or asks for its health file @smoke @req:SPRK-006 @eval:no-request-leaves-the-site', async ({ page }) => {
  const health: string[] = [];
  page.on('request', (request) => {
    if (new URL(request.url()).pathname === '/health.json') health.push(request.url());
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
