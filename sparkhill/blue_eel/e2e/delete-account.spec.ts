import { readFileSync } from 'node:fs';
import { expect, test, type Page } from './csp';
import { mockAccount } from './account';
import { goToView } from './settings-panel';

/**
 * Delete my account and Keep my account (src/components/your_account.rs,
 * risk decision 0004) with Auth0 and the API Worker mocked: deleting asks
 * once, sends the ID token of a fresh sign-in, and from then on the app
 * shows the account nothing but Keep my account and Erase now instead,
 * also after the next sign-in. Before that, any adult can save a copy of
 * everything Blue Eel keeps about them (src/components/save_copy.rs).
 */

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://api.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};
const ERASE_AT = Date.UTC(2027, 2, 23);

type State = { state: string; erase_at?: number };

/** Mocks an educator's account; returns what was asked of the account service. */
async function mock(page: Page, start: State = { state: 'open' }): Promise<unknown[]> {
  const asked: unknown[] = [];
  let now = start;
  const json = (status: number, body: unknown) => ({
    status,
    headers: { ...CORS, 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', 'code-1');
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(json(200, { access_token: 'token-1', id_token: 'id-1', token_type: 'Bearer', expires_in: 3600 }));
  });
  await mockAccount(page, { roles: () => ['educator'] });
  // Registered after mockAccount, so it is asked first: 403 while deleted.
  await page.route(`${API}/me`, async (route) => {
    if (route.request().method() === 'OPTIONS' || now.state === 'open') return route.fallback();
    await route.fulfill(json(403, { error: 'This account is deleted.' }));
  });
  await page.route(`${API}/account/deletion`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    if (request.method() === 'POST') {
      const ask = request.postDataJSON();
      asked.push(ask);
      if (ask.action === 'delete') now = { state: 'deleted', erase_at: ERASE_AT };
      if (ask.action === 'keep') now = { state: 'open' };
      if (ask.action === 'erase_now') now = { state: 'erasing' };
    }
    await route.fulfill(json(200, now));
  });
  return asked;
}

async function signIn(page: Page) {
  await page.goto('/');
  await goToView(page, /Sign in/);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
}

test('a grown-up deletes their account, then keeps it @req:SPRK-029 @eval:delete-account-screens', async ({ page }) => {
  const asked = await mock(page);
  await signIn(page);
  await page.locator('.actor-chip').click();
  await page.getByRole('link', { name: 'Your account' }).click();
  await expect(page).toHaveURL(/\/account$/);
  await page.getByRole('button', { name: 'Delete my account' }).click();
  await expect(page.getByRole('heading', { name: 'Delete your account?' })).toBeVisible();
  await expect(page.getByText('On Blue Eel some things are erased straight away')).toBeVisible();
  await page.getByRole('button', { name: 'Delete my account' }).click();

  await expect(page.getByRole('heading', { name: 'This account is deleted' })).toBeVisible();
  await expect(page.getByText('erased for good on Mar 23, 2027')).toBeVisible();
  await expect(page.getByRole('link', { name: 'Your account' })).toHaveCount(0);
  expect(asked).toEqual([{ action: 'delete', id_token: 'id-1' }]);

  // The next sign-in opens only the way back.
  await signIn(page);
  await page.getByRole('button', { name: 'Keep my account' }).click();
  await expect(page.getByRole('heading', { name: 'This account is deleted' })).toHaveCount(0);
  await expect(page.locator('.actor-chip')).toContainText('Educator');
  expect(asked).toHaveLength(2);
  expect(asked[1]).toMatchObject({ action: 'keep' });
});

test('a teacher saves a copy of everything before either delete @req:SPRK-029 @eval:save-a-copy-first', async ({ page }) => {
  const asked = await mock(page);
  const sent: unknown[] = [];
  const zip = 'UEsFBgAAAAAAAAAAAAAAAAAAAAAAAA==';
  const name = 'blue-eel-account-2026-12-27.zip';
  await page.route(`${API}/guardian`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    if (route.request().method() === 'POST') sent.push(route.request().postDataJSON());
    await route.fulfill({
      status: 200,
      headers: { ...CORS, 'content-type': 'application/json' },
      body: JSON.stringify({ file_name: name, zip_base64: zip }),
    });
  });
  await signIn(page);
  await page.locator('.actor-chip').click();
  await page.getByRole('link', { name: 'Your account' }).click();

  const saves = async (button: string) => {
    const download = page.waitForEvent('download');
    await page.getByRole('button', { name: button }).click();
    const file = await download;
    expect(file.suggestedFilename()).toBe(name);
    expect(readFileSync(await file.path()).toString('base64')).toBe(zip);
    await expect(page.getByText(`Saved ${name}.`).last()).toBeVisible();
  };
  await saves('Save a copy of everything');
  for (const open of ['Delete my account', 'Delete only my Blue Eel data']) {
    await page.getByRole('button', { name: open }).click();
    await saves('Save a copy first');
    await page.getByRole('button', { name: 'Cancel' }).click();
  }
  // Nothing was deleted, and each copy is of the whole account.
  expect(asked).toEqual([]);
  expect(sent).toEqual(Array(3).fill({ action: 'export', learner: null }));
});

test('a deleted account can be erased now instead @req:SPRK-029 @eval:delete-account-screens', async ({ page }) => {
  const asked = await mock(page, { state: 'deleted', erase_at: ERASE_AT });
  await signIn(page);
  await page.getByRole('button', { name: 'Erase now instead' }).click();
  await expect(page.getByText('being erased for good')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Keep my account' })).toHaveCount(0);
  expect(asked).toEqual([{ action: 'erase_now', id_token: 'id-1' }]);
});
