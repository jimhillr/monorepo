import { expect, test } from './app';

/**
 * Fans need no account and pay nothing for the admin's page (BEAR-026,
 * decision 0029): it is a bundle of its own, at /admin.
 */
test('no page for fans calls sign-in or asks about flags', { tag: '@smoke' }, async ({ page }) => {
  await page.route('**/api/{feedback,exposure,visit}', (route) => route.fulfill({ status: 202 }));
  const asked: string[] = [];
  page.on('request', (request) => asked.push(request.url()));
  await page.goto('/');
  await page.waitForLoadState('networkidle');
  await page.getByRole('link', { name: 'Schedule' }).first().click();
  await expect(page).toHaveURL(/\/schedule/);

  expect(asked.length).toBeGreaterThan(0);
  const signIn = (url: string) => /account\.jimhillr\.com|\/v1\/flags|\/api\/me|\/admin/.test(url);
  expect(asked.filter(signIn)).toEqual([]);
  expect(await page.evaluate(() => sessionStorage.getItem('auth_app_state'))).toBeNull();
  await expect(page.locator('a[href*="admin"]')).toHaveCount(0);
});

// On the live site only: /admin is written at release (bear_down/cloudflare),
// and its own tests are in ../../admin/tests.
test('the admin page asks before it signs anyone in, under its own policy', { tag: '@smoke' }, async ({ page, rawGoto }) => {
  test.skip(!process.env.BASE_URL, 'the page is built at release; the dev server has none');
  const started: string[] = [];
  page.on('request', (request) => {
    if (request.url().includes('/authorize')) started.push(request.url());
  });
  const answer = await rawGoto('/admin');
  const headers = answer?.headers() ?? {};
  const policy = headers['content-security-policy'];
  expect(policy).toContain("connect-src 'self' https://account.jimhillr.com;");
  expect(policy).not.toContain('cloudflareinsights');
  expect(headers['x-robots-tag']).toBe('noindex');
  await expect(page.getByRole('button', { name: 'Sign in with jimhillr' })).toBeVisible();
  expect(started).toEqual([]);
});
