import { signInAsExpert } from './expert';
import { expect, test, type Page } from './csp';
import { mock, startSession } from './learner-session';

/**
 * Counting use (sparkhill decision 0010, SPRK-039): what really leaves the
 * browser. The rules are unit tests in src/usage.rs and the Worker's
 * src/usage/tests.rs.
 */

interface Sent {
  path: string;
  body: Record<string, unknown>;
  cookie: string | undefined;
  authorization: string | undefined;
}

/** Everything the page posts about its use, answered as the Worker does. */
async function used(page: Page): Promise<Sent[]> {
  const sent: Sent[] = [];
  await page.route(/\/api\/(visit|crash)$/, async (route) => {
    const request = route.request();
    const headers = await request.allHeaders();
    sent.push({
      path: new URL(request.url()).pathname,
      body: request.postDataJSON(),
      cookie: headers.cookie,
      authorization: headers.authorization,
    });
    await route.fulfill({ status: 202, body: 'ok' });
  });
  return sent;
}

const visit = (starts: boolean): Sent => ({ path: '/api/visit', body: { starts }, cookie: undefined, authorization: undefined });

/** Waits longer than the page waits to be idle, so a post would have left. */
const settle = (page: Page) => page.evaluate(() => new Promise((done) => requestIdleCallback(() => requestIdleCallback(done), { timeout: 6000 })));

/** A script on the page fails, with a learner's name in its message. */
const breakPage = (page: Page) =>
  page.evaluate(() => {
    setTimeout(() => {
      throw new TypeError("Zephyrina can't be read");
    });
  });

test('a page load says one yes or no and keeps nothing @req:SPRK-039 @eval:use-counted-never-in-a-session', async ({ page }) => {
  const sent = await used(page);
  await page.goto('/');
  await expect.poll(() => sent).toEqual([visit(true)]);
  await page.reload();
  await expect.poll(() => sent).toEqual([visit(true), visit(false)]);
  const kept = await page.evaluate(() => [...Object.keys(localStorage), ...Object.keys(sessionStorage), document.cookie].join());
  expect(kept).not.toMatch(/visit|count|usage/);

  // A guest may be a child: their crash isn't reported.
  await breakPage(page);
  await settle(page);
  expect(sent).toHaveLength(2);
});

test('a browser that asks not to be tracked, or was left out on Privacy, sends nothing @req:SPRK-039 @eval:use-counted-never-in-a-session', async ({ page, context }) => {
  const sent = await used(page);
  await page.goto('/privacy');
  await expect.poll(() => sent).toHaveLength(1);
  await page.getByRole('button', { name: "Don't count this browser" }).click();
  await expect(page.getByText("This browser isn't counted.")).toBeVisible();
  await page.reload();
  await expect(page.getByRole('button', { name: 'Count this browser', exact: true })).toBeVisible();
  await settle(page);
  expect(sent).toHaveLength(1);

  const other = await context.newPage();
  const fromOther = await used(other);
  await other.addInitScript(() => {
    localStorage.clear();
    Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true });
  });
  await other.goto('/');
  await expect(other.getByRole('link', { name: 'Try a letter' })).toBeVisible();
  await settle(other);
  expect(fromOther).toEqual([]);
});

test('a learner\'s session sends nothing, not even after a reload or a crash @req:SPRK-039 @eval:use-counted-never-in-a-session', async ({ page }) => {
  await mock(page);
  const sent = await used(page);
  await startSession(page, '15');
  // The grown-up's own page loads, before the session, did count.
  const before = sent.length;
  expect(before).toBeGreaterThan(0);
  expect(sent.every((s) => s.path === '/api/visit')).toBe(true);

  await breakPage(page);
  // The session is still running after a reload (a phone hides the name).
  await page.reload();
  await expect(page.locator('.brand-learner')).toBeAttached();
  await page.clock.runFor(10_000);
  await breakPage(page);
  await page.clock.runFor(10_000);
  expect(sent).toHaveLength(before);
});

test('a signed-in adult\'s crash says where, never what it said or who @req:SPRK-039 @eval:use-counted-never-in-a-session', async ({ page }) => {
  const sent = await used(page);
  await page.goto('/');
  await signInAsExpert(page);
  await expect(page).toHaveURL(/\/(start-here|questions)$/);
  const opened = new URL(page.url()).pathname.slice(1);
  await breakPage(page);
  const crashes = () => sent.filter((s) => s.path === '/api/crash');
  await expect.poll(crashes).toEqual([
    { path: '/api/crash', body: { page: opened, place: 'js:TypeError', version: expect.stringMatching(/^\d+\.\d+\.\d+$/) }, cookie: undefined, authorization: undefined },
  ]);
  // One a page load.
  await breakPage(page);
  await settle(page);
  expect(crashes()).toHaveLength(1);
  expect(JSON.stringify(sent)).not.toContain('Zephyrina');
});

test('the admin reads the numbers on Usage @req:SPRK-039 @eval:use-counted-never-in-a-session', async ({ page }) => {
  await used(page);
  await page.goto('/usage');
  await expect(page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true })).toBeVisible();
  await page.goto('/');
  await signInAsExpert(page, { admin: true });
  await expect(page).toHaveURL(/\/admin$/);
  await page.getByRole('link', { name: /^Usage/ }).or(page.getByRole('button', { name: 'Menu' })).first().click();
  if (!page.url().endsWith('/usage')) await page.getByRole('dialog', { name: 'Menu' }).getByRole('link', { name: /^Usage/ }).click();
  const main = page.getByRole('main');
  await expect(main.getByText('Visitors: 96 to 1004')).toBeVisible();
  await expect(main.getByText('Adults who signed in: 58')).toBeVisible();
  await expect(main.getByRole('row', { name: /2026-12-29 sharing src\/grants\.rs:88/ })).toBeVisible();
});
