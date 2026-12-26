import { test, expect } from './app';
import { guideWithAPick } from './guides';
import { pagesHeaders } from './pages-headers';

/**
 * The page runs under the Content-Security-Policy that Cloudflare Pages
 * sends from public/_headers, with no 'unsafe-inline' styles: the theme and
 * the page's own sheet are linked files.
 */
const csp = pagesHeaders()['content-security-policy'];

test('the page is styled under the deployed CSP with no inline styles', { tag: '@smoke' }, async ({ page, request }) => {
  expect(csp).not.toContain("'unsafe-inline'");
  await page.route('**/api/{feedback,exposure,visit}', (route) =>
    route.fulfill({ status: 202 }),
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

  // A guide with a pick (on a live run, another team's when the Bears have
  // none left this week), at the time it was built, before its kickoffs, so
  // games still show their picks.
  const { guide, path, picks } = await guideWithAPick(request);
  await page.clock.setFixedTime(new Date(guide.generated_at));
  await page.goto(path);
  await expect(page.locator('li.game').first()).toBeVisible();

  // The Bears theme and style.css both applied: the masthead has its navy
  // hero color and the pick's pill its capitals.
  const hero = await page
    .locator('header.ds-masthead')
    .evaluate((el) => getComputedStyle(el).backgroundColor);
  expect(hero).not.toBe('rgba(0, 0, 0, 0)');
  if (picks) {
    const pill = page.locator('ol.picks li.game .root').first();
    expect(await pill.evaluate((el) => getComputedStyle(el).textTransform)).toBe('uppercase');
  } else {
    test.info().annotations.push({ type: 'no-picks', description: 'no team\'s live guide has a pick, so no pill to check' });
  }
  expect(violations).toEqual([]);
});
