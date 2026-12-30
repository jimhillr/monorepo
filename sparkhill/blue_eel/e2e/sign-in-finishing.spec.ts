import { expect, test, type Page } from './csp';
import { mock } from './learner-session';

/**
 * Coming back from signing in, Blue Eel says it is finishing, never the
 * signed-out home page with Sign in on it, however slow the app file, the
 * sign-in's last step or the account is (src/components/sign_in_finishing.rs,
 * public/assets/first-paint.js).
 */

const WORDS = 'Signing you in…';

/** Holds every answer to `url` back until the returned function is called. */
async function hold(page: Page, url: string): Promise<() => void> {
  let release!: () => void;
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(url, async (route) => {
    await held;
    await route.fallback();
  });
  return release;
}

/** Nothing on the page says nobody is signed in. */
async function neverSignedOut(page: Page) {
  await expect(page.getByRole('link', { name: 'Sign in' })).toHaveCount(0);
  await expect(page.getByText('Writing made simple!').filter({ visible: true })).toHaveCount(0);
  await expect(page.getByText('Guest', { exact: true }).filter({ visible: true })).toHaveCount(0);
}

/** Presses Sign in on Your account. */
async function signIn(page: Page) {
  await page.goto('/account');
  await page.locator('#main').getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
}

test('says it is finishing until the account is read, then opens the page it began on', async ({ page }) => {
  await mock(page);
  const token = await hold(page, '**/oauth/token');
  const account = await hold(page, '**/api/me');
  await signIn(page);
  await expect(page.getByRole('status')).toHaveText(WORDS);
  await neverSignedOut(page);

  token();
  await page.waitForRequest((r) => r.url().endsWith('/api/me'));
  await expect(page.getByRole('status')).toHaveText(WORDS);
  await neverSignedOut(page);

  account();
  await expect(page).toHaveURL(/\/account$/);
  await expect(page.getByRole('main')).toContainText('Signed in as pat@example.com.');
  await expect(page.getByText(WORDS)).toHaveCount(0);
});

test('says it before the app has loaded too', async ({ page }) => {
  await mock(page);
  await signIn(page);
  await expect(page.getByRole('main')).toContainText('Signed in as pat@example.com.');
  const wasm = await hold(page, '**/*.wasm');
  // `dx serve` prerenders nothing, so without a built site (BASE_URL) the
  // home page's copy is put where release puts it.
  if (!process.env.BASE_URL) {
    const copy =
      '<div class="shell"><header class="app-header"><a class="brand">Blue Eel</a><button class="actor-chip">Guest</button></header>' +
      '<div class="shell-body"><aside class="rail"><a href="/sign-in">Sign in</a></aside>' +
      '<main class="app-main"><h2>Writing made simple!</h2></main></div></div>';
    await page.route(/\/(\?.*)?$/, async (route) => {
      const response = await route.fetch();
      const html = await response.text();
      const filled = html.replace('<div id="first-paint"></div>', `<div id="first-paint">${copy}</div>`);
      expect(filled).not.toBe(html);
      await route.fulfill({ response, body: filled });
    });
  }
  const said = () =>
    page.locator('#first-paint main').evaluate((main) => getComputedStyle(main, '::before').content);

  await page.goto('/?state=s&code=c', { waitUntil: 'commit' });
  await expect(page.locator('#first-paint .brand')).toBeVisible();
  expect(await said()).toBe(`"${WORDS}"`);
  await neverSignedOut(page);

  // Any other visit sees the home page.
  await page.goto('/?practice=b', { waitUntil: 'commit' });
  await expect(page.locator('#first-paint').getByText('Writing made simple!')).toBeVisible();
  expect(await said()).toBe('none');
  wasm();
});
