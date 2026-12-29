import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test, expect, consent, COUNTED, stubFans, type Page } from './app';
import { pagesHeaders } from './pages-headers';

/**
 * Counting visitors and visits (decision 0023): the page says it opened and
 * whether that starts a visit, and nothing else. The rules are unit tests in
 * `src/visits.rs`; these check what really leaves the browser, from the app
 * and from the static pages, which count by the same rules.
 */
async function visits(page: Page): Promise<unknown[]> {
  const sent: unknown[] = [];
  await stubFans(page);
  await page.route('**/api/visit', async (route) => {
    sent.push(JSON.parse(route.request().postData() ?? 'null'));
    await route.fulfill({ status: 202 });
  });
  return sent;
}

const kept = (page: Page) =>
  page.evaluate(() => [...Object.keys(localStorage), ...Object.keys(sessionStorage), document.cookie].filter((k) => /visit/.test(k)));

test.describe('a visitor who has not answered the privacy question', () => {
  test.use({ freshVisit: true });

  test('is counted once a load, and nothing is kept for it', async ({ page }) => {
    const sent = await visits(page);
    await page.goto('/');
    await expect.poll(() => sent, COUNTED).toEqual([{ starts: true }]);
    await page.reload();
    await expect.poll(() => sent, COUNTED).toEqual([{ starts: true }, { starts: false }]);
    expect(await kept(page)).toEqual([]);
  });

  test('is not counted with Global Privacy Control on', async ({ page }) => {
    const sent = await visits(page);
    await page.addInitScript(() => {
      Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true });
    });
    await page.goto('/');
    await expect(page.locator('li.game').first()).toBeVisible();
    expect(sent).toEqual([]);
  });
});

test('a fan who said no to measurement is not counted', async ({ page }) => {
  await consent(page, ['experiment']);
  const sent = await visits(page);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  expect(sent).toEqual([]);
});

/** The static pages `cli/src/chrome.rs` writes, one of each kind. */
const STATIC = ['/standings', '/injuries', '/stats', '/stats/DET', '/help', '/money'];

/**
 * Serves them, which the dev server doesn't have, as pages that run the real
 * script, read from disk (chrome.rs's tests pin that every one links it), and
 * sends every page with the headers the site has: the Referrer-Policy decides
 * whether a page can tell it was opened from another of ours.
 */
async function serveStaticPages(page: Page) {
  const headers = pagesHeaders();
  const script = readFileSync(join(__dirname, '..', '..', 'cli', 'src', 'visits.js'), 'utf8');
  const html = '<!DOCTYPE html><html lang="en-US"><head><title>A static page</title><script src="/pages.js"></script></head><body><a href="/">Picks</a> <a href="/money">Money</a></body></html>';
  await page.route('**/pages.js', (route) => route.fulfill({ contentType: 'text/javascript', body: script }));
  await page.route(
    (url) => STATIC.includes(url.pathname),
    (route) => route.fulfill({ contentType: 'text/html', headers, body: html }),
  );
  await page.route(
    (url) => url.pathname === '/',
    async (route) => {
      const response = await route.fetch();
      await route.fulfill({ response, headers: { ...response.headers(), 'referrer-policy': headers['referrer-policy'] } });
    },
  );
}

test.describe('the static pages', () => {
  test.use({ freshVisit: true });

  test('each count once a load, and keep nothing', async ({ page }) => {
    const sent = await visits(page);
    await serveStaticPages(page);
    for (const path of STATIC) {
      sent.length = 0;
      await page.goto(path);
      await expect.poll(() => sent, path).toEqual([{ starts: true }]);
      await page.reload();
      await expect.poll(() => sent, path).toEqual([{ starts: true }, { starts: false }]);
      expect(await kept(page), path).toEqual([]);
    }
  });

  test('going between them and the app is one visit', async ({ page }) => {
    const sent = await visits(page);
    await serveStaticPages(page);
    await page.goto('/standings');
    await expect.poll(() => sent).toEqual([{ starts: true }]);
    await page.getByRole('link', { name: 'Money' }).click();
    await expect.poll(() => sent).toEqual([{ starts: true }, { starts: false }]);
    await page.getByRole('link', { name: 'Picks' }).click();
    await expect.poll(() => sent, COUNTED).toEqual([{ starts: true }, { starts: false }, { starts: false }]);
    // The app's own menu, back to a static page.
    await page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Standings' }).click();
    await expect(page).toHaveTitle('A static page');
    await expect.poll(() => sent).toEqual([{ starts: true }, { starts: false }, { starts: false }, { starts: false }]);
  });

  test('coming back after half an hour starts another visit', async ({ page }) => {
    const sent = await visits(page);
    await serveStaticPages(page);
    await page.clock.install();
    await page.goto('/standings');
    await expect.poll(() => sent).toEqual([{ starts: true }]);
    const away = async (minutes: number) => {
      const show = (hidden: boolean) =>
        page.evaluate((value) => {
          Object.defineProperty(document, 'hidden', { configurable: true, get: () => value });
          document.dispatchEvent(new Event('visibilitychange'));
        }, hidden);
      await show(true);
      await page.clock.fastForward(minutes * 60_000);
      await show(false);
    };
    await away(29);
    await away(31);
    await expect.poll(() => sent).toEqual([{ starts: true }, { starts: true }]);
  });

  for (const signal of ['doNotTrack', 'globalPrivacyControl']) {
    test(`are not counted with ${signal} on`, async ({ page }) => {
      const sent = await visits(page);
      await serveStaticPages(page);
      await page.addInitScript((name) => {
        Object.defineProperty(navigator, name, { get: () => (name === 'doNotTrack' ? '1' : true) });
      }, signal);
      await page.goto('/standings');
      await page.waitForLoadState('networkidle');
      expect(sent).toEqual([]);
    });
  }
});

test('a no to measurement covers the static pages, a yes counts there', async ({ page, context }) => {
  await consent(page, ['experiment']);
  const sent = await visits(page);
  await serveStaticPages(page);
  await page.goto('/standings');
  await page.waitForLoadState('networkidle');
  expect(sent).toEqual([]);

  const agreed = await context.newPage();
  await consent(agreed, ['measurement']);
  const counted = await visits(agreed);
  await serveStaticPages(agreed);
  await agreed.goto('/standings');
  await expect.poll(() => counted).toEqual([{ starts: true }]);
});
