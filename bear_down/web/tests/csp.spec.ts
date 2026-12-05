import { test, expect } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The page runs under the Content-Security-Policy that Cloudflare Pages
 * sends from public/_headers, with no 'unsafe-inline' styles: the theme and
 * the page's own sheet are linked files, and the meter width is set through
 * the CSSOM, which the policy allows.
 */
const csp = readFileSync(join(__dirname, '..', 'public', '_headers'), 'utf8')
  .split('\n')
  .map((l) => l.trim())
  .find((l) => l.startsWith('Content-Security-Policy:'))!
  .replace('Content-Security-Policy:', '')
  .trim();

test('the page is styled under the deployed CSP with no inline styles', { tag: '@smoke' }, async ({ page }) => {
  expect(csp).not.toContain("'unsafe-inline'");
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.route(
    (url) => url.pathname === '/' || url.pathname === '/index.html',
    async (route) => {
      const response = await route.fetch();
      await route.fulfill({
        response,
        headers: { ...response.headers(), 'content-security-policy': csp },
      });
    },
  );
  const violations: string[] = [];
  page.on('console', (msg) => {
    if (msg.text().includes('Content Security Policy')) violations.push(msg.text());
  });

  // Before the week's kickoffs, so games still show their picks and meters.
  await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
  await page.goto('/?arm=a');
  await expect(page.locator('li.game').first()).toBeVisible();

  // The Bears theme and style.css both applied: the masthead has its navy
  // hero colour and the top pick's meter has a width.
  const hero = await page
    .locator('header.ds-masthead')
    .evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(hero).not.toBe('rgba(0, 0, 0, 0)');
  const fill = page.locator('li.game .meter-fill').first();
  expect(await fill.evaluate((el) => (el as HTMLElement).style.width)).toMatch(/^\d+%$/);
  expect(await fill.evaluate((el) => el.getBoundingClientRect().width)).toBeGreaterThan(0);
  expect(violations).toEqual([]);
});
