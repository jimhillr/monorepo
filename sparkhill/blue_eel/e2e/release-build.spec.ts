import { expect, test, type Page } from './csp';

/**
 * What only the built site can get wrong. `dx serve` and the Rust tests run
 * a different build from the one people use, so on 2026-12-22 a release-only
 * step (`dx bundle --wasm-split`, src/parts.rs) blanked the sign-in address while every
 * test passed: Auth0 got `/authorize?&&&&` and answered with an error page.
 * The `@smoke` tests run after each deploy against the live site (BASE_URL).
 */
const AUTH0 = 'https://account.jimhillr.com';

async function startSignIn(page: Page) {
  await page.goto('/sign-in');
  await page.locator('#main').getByRole('button', { name: 'Sign in', exact: true }).click();
}

test('sign-in asks Auth0 for everything it needs @smoke @req:SPRK-036 @eval:sign-in-asks-auth0-in-full', async ({ page, baseURL }) => {
  let asked: URL | undefined;
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    asked = new URL(route.request().url());
    await route.fulfill({ status: 200, contentType: 'text/html', body: 'Auth0' });
  });
  await startSignIn(page);
  await expect.poll(() => asked?.href).toBeTruthy();
  const query = Object.fromEntries(asked!.searchParams);
  expect(query).toEqual({
    response_type: 'code',
    client_id: 'n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE', // CLIENT_ID in src/learner_session.rs
    redirect_uri: `${new URL(baseURL ?? 'http://localhost:8080').origin}/`,
    audience: 'https://jimhillr-blue-eel-manage.pages.dev/api',
    scope: 'openid',
    code_challenge_method: 'S256',
    prompt: 'login',
    max_age: '0',
    state: expect.stringMatching(/.+/),
    nonce: expect.stringMatching(/.+/),
    code_challenge: expect.stringMatching(/.+/),
  });
});

test("sign-in opens Auth0's login page, not an error @smoke @req:SPRK-036 @eval:sign-in-reaches-the-login-page", async ({ page }) => {
  test.skip(!process.env.BASE_URL, "Auth0 sends people back only to the live site, so it refuses a local one");
  await startSignIn(page);
  // Auth0 checks the application, callback and API before it shows this
  // page; anything wrong stays on /authorize or goes to an error page.
  await expect(page).toHaveURL(new RegExp(`^${AUTH0}/u/login`), { timeout: 20_000 });
  await expect(page.getByRole('textbox', { name: /email/i })).toBeVisible();
});

/** Every wasm file the page asks for, by file name. */
function wasmFiles(page: Page): string[] {
  const files: string[] = [];
  page.on('request', (request) => {
    const name = new URL(request.url()).pathname.split('/').pop() ?? '';
    if (name.endsWith('.wasm')) files.push(name);
  });
  return files;
}

/** The split parts (src/parts.rs), which only a built site has. */
const parts = (files: string[]) => files.filter((name) => name.startsWith('module_'));

test("a learner's visit downloads neither the grown-ups' nor the experts' part @smoke", async ({ page }) => {
  test.skip(!process.env.BASE_URL, 'dx serve does not split the wasm');
  const files = wasmFiles(page);
  await page.goto('/letter');
  await expect(page.getByRole('button', { name: 'Start' })).toBeEnabled();
  expect(files.filter((name) => name.startsWith('blue_eel_bg'))).toHaveLength(1);
  expect(parts(files)).toEqual([]);
});

test("a grown-up's page fetches its part and works @smoke", async ({ page }) => {
  const files = wasmFiles(page);
  await page.goto('/join');
  const open = page.locator('#main').getByRole('button', { name: 'Open the invitation' });
  await expect(open).toBeDisabled();
  await page.locator('#main').getByLabel('The code you were given').fill('K7M2-QX9P-WR');
  await expect(open).toBeEnabled();
  if (process.env.BASE_URL) expect(parts(files)).toHaveLength(1);
});

test("an experts' page draws @smoke", async ({ page }) => {
  const files = wasmFiles(page);
  await page.goto('/experts');
  await expect(page.getByRole('heading', { name: 'Experts', level: 1 })).toBeVisible();
  await expect(page.locator('#main').getByRole('button', { name: 'Sign in' })).toBeVisible();
  if (process.env.BASE_URL) expect(parts(files)).toHaveLength(1);
});

test('the site has every file of this version and of the one before it @smoke', async ({ page, request }) => {
  test.skip(!process.env.BASE_URL, 'only a deployed site lists its files (chores carry-files)');
  await page.goto('/');
  const script = await page.locator('script[type=module]').getAttribute('src');
  const list = await (await request.get('/build-files.txt')).text();
  const files = list.split('\n').slice(1).filter(Boolean).map((line) => line.split(' ')[2]);
  expect(files).toContain(script!.replace(/^\/(\.\/)?/, ''));
  for (const file of files) expect((await request.head(`/${file}`)).status(), file).toBe(200);
});
