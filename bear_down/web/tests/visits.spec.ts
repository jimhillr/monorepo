import { test, expect, consent, stubFans, type Page } from './app';

/**
 * Counting visitors and visits (decision 0023): the page says it opened and
 * whether that starts a visit, and nothing else. The rules are unit tests in
 * `src/visits.rs`; these check what really leaves the browser.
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
    await expect.poll(() => sent).toEqual([{ starts: true }]);
    await page.reload();
    await expect.poll(() => sent).toEqual([{ starts: true }, { starts: false }]);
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
