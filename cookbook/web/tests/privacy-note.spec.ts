import { test, expect } from '@playwright/test';
import { readFileSync } from 'fs';
import { join } from 'path';

/**
 * Session replay (decision 0001): the home page says visits may be recorded,
 * and PostHog never loads off the production host, so local runs, previews
 * and smoke tests spend no recordings.
 */
test.describe('Session replay privacy', () => {
  test('the home page shows the privacy note', async ({ page }) => {
    await page.goto('/');
    const note = page.locator('.privacy-note');
    await expect(note).toContainText('recorded with PostHog');
    await expect(note).toContainText('never recorded');
  });

  test('PostHog does not load off the production host', async ({ page }) => {
    const posthogRequests: string[] = [];
    page.on('request', (request) => {
      const host = new URL(request.url()).hostname;
      if (host === 'posthog.com' || host.endsWith('.posthog.com')) posthogRequests.push(request.url());
    });
    await page.goto('/');
    await expect(page.locator('.privacy-note')).toBeVisible();
    expect(posthogRequests).toEqual([]);
  });
});

/**
 * The real index.html and posthog.js, served as the production host to a
 * browser that looks like a visitor's. No request leaves the browser: the
 * site comes from disk and PostHog's script is empty.
 */
test.describe('Session replay on the production host', () => {
  const PRODUCTION = 'https://cookbook.jimhillr.com';
  const file = (path: string) => readFileSync(join(__dirname, '..', path), 'utf8');

  test.use({ userAgent: 'Mozilla/5.0 (a visitor)' });

  for (const { path, loads } of [
    { path: '/', loads: true },
    { path: '/recipe/1', loads: true },
    { path: '/?utm_source=book', loads: true },
    { path: '/?code=made-up&state=made-up', loads: false },
    { path: '/?error=access_denied&state=made-up', loads: false },
    { path: '/curators', loads: false },
    { path: '/curators/', loads: false },
  ]) {
    test(`PostHog ${loads ? 'loads' : 'stays off'} at ${path}`, async ({ page }) => {
      const posthogRequests: string[] = [];
      await page.addInitScript(() => {
        Object.defineProperty(Navigator.prototype, 'webdriver', { get: () => false });
      });
      await page.route('**/*', (route) => {
        const url = new URL(route.request().url());
        if (url.hostname.endsWith('.posthog.com')) {
          posthogRequests.push(url.href);
          return route.fulfill({ contentType: 'text/javascript', body: '' });
        }
        if (url.origin !== PRODUCTION) return route.abort();
        if (url.pathname === '/posthog.js') {
          return route.fulfill({ contentType: 'text/javascript', body: file('public/posthog.js') });
        }
        if (route.request().resourceType() !== 'document') return route.abort();
        return route.fulfill({ contentType: 'text/html', body: file('index.html') });
      });
      // The load event waits for the script the loader adds.
      await page.goto(`${PRODUCTION}${path}`);
      expect(posthogRequests).toEqual(
        loads ? ['https://us-assets.i.posthog.com/static/array.js'] : [],
      );
    });
  }
});
