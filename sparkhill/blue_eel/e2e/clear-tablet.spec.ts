import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, test, type Page } from './csp';
import { mockAccount } from './account';

/**
 * A guardian's learner leaves the tablet too (src/forget.rs, sparkhill
 * decision 0006 item 7): deleting the learner on Data, or everything Blue
 * Eel keeps on Your account, also removes the practice kept under the
 * learner's ID in this browser, and **Clear from this tablet** removes it
 * without deleting them. Auth0 and the API Worker are mocked;
 * guardian-worker.spec.ts deletes a learner with the real one.
 */

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://api.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};
const wire = (name: string) =>
  JSON.parse(readFileSync(resolve(__dirname, `../../blue_eel_manage_worker/tests/${name}-wire.json`), 'utf8'));

/** Robin and Sam are only this guardian's; Kit has a second guardian too. */
const LEARNERS = [
  { id: 'l-robin', nickname: 'Robin', avatar: 'otter', consent_level: 0, guardians: 1 },
  { id: 'l-sam', nickname: 'Sam', avatar: 'fox', consent_level: 0, guardians: 1 },
  { id: 'l-kit', nickname: 'Kit', avatar: 'owl', consent_level: 0, guardians: 2 },
];

/** Everything Blue Eel keeps in the browser for the learner with ID `id`. */
const kept = (id: string) => [
  `blueeel.mode.tracing-check.@${id}`,
  `blueeel.place.@${id}`,
  `blueeel.progress.letter.@${id}`,
  `blueeel.progress.word.@${id}#hi,fun`,
  `blueeel.session_choices.@${id}`,
];
/** A guest's practice and the tablet's own settings. */
const OTHERS = ['blueeel.place.Ada', 'blueeel.progress.letter.Ada', 'blueeel.technique'];

/** Mocks Auth0 and the Worker for a guardian of [`LEARNERS`]; returns the actions the Worker was sent. */
async function mock(page: Page): Promise<string[]> {
  const actions: string[] = [];
  let learners = [...LEARNERS];
  const json = (body: unknown) => ({
    status: 200,
    headers: { ...CORS, 'content-type': 'application/json' },
    body: JSON.stringify(body),
  });
  await mockAccount(page, { roles: () => ['guardian'] });
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', 'code-1');
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oidc/logout**`, (route) =>
    route.fulfill({ status: 302, headers: { location: `${ORIGIN}/` } }),
  );
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill(json({ access_token: 'token-1', id_token: 'id-1', token_type: 'Bearer', expires_in: 3600 }));
  });
  await page.route(`${API}/account/deletion`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    if (request.method() !== 'POST') return route.fulfill(json({ state: 'open' }));
    actions.push(`account ${request.postDataJSON().action}`);
    await route.fulfill(json({ state: 'deleted', erase_at: Date.UTC(2027, 2, 23) }));
  });
  await page.route(`${API}/guardian`, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    if (request.method() === 'POST') {
      const action = request.postDataJSON();
      const learner = learners.find((l) => l.id === action.learner);
      if (action.action === 'data') return route.fulfill(json({ ...wire('rights').data, learner }));
      actions.push(`${action.action} ${action.learner ?? ''}`.trim());
      if (action.action === 'delete_learner') learners = learners.filter((l) => l !== learner);
      if (action.action === 'delete_account') learners = [];
    }
    await route.fulfill(json({ ...wire('guardians').page, code: null, learners }));
  });
  return actions;
}

/** Signs the guardian in at `path`, on a tablet every learner and a guest practiced on. */
async function open(page: Page, path: string) {
  await page.goto('/privacy');
  await page.evaluate(
    (keys) => keys.forEach((key) => localStorage.setItem(key, 'kept')),
    [...LEARNERS.flatMap((l) => kept(l.id)), ...OTHERS],
  );
  await page.goto(path);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
}

/** Which of the seeded keys the browser still has, in order. */
const left = (page: Page) =>
  page.evaluate(() =>
    Object.keys(localStorage)
      .filter((key) => key.includes('.@') || localStorage.getItem(key) === 'kept')
      .sort(),
  );

test('deleting a learner clears their practice from the tablet, and only theirs @eval:delete-clears-the-tablet', async ({ page }) => {
  const actions = await mock(page);
  await open(page, '/data');
  const data = page.getByRole('region', { name: "Your learners' data" });
  await data.getByRole('button', { name: 'Delete Robin…' }).click();
  await expect(data.getByRole('alert')).toContainText('Another tablet keeps its copy');
  expect(await left(page)).toEqual(expect.arrayContaining(kept('l-robin')));
  await data.getByRole('button', { name: 'Yes, delete Robin' }).click();
  await expect(data).toContainText('Nickname: Sam.');
  expect(actions).toEqual(['delete_learner l-robin']);
  expect(await left(page)).toEqual([...kept('l-sam'), ...kept('l-kit'), ...OTHERS].sort());
});

test('a guardian clears one learner from the tablet without deleting them @eval:delete-clears-the-tablet', async ({ page }) => {
  const actions = await mock(page);
  await open(page, '/data');
  const data = page.getByRole('region', { name: "Your learners' data" });
  await data.getByRole('button', { name: 'Clear Robin from this tablet…' }).click();
  await data.getByRole('button', { name: 'Keep it' }).click();
  expect(await left(page)).toEqual(expect.arrayContaining(kept('l-robin')));
  await data.getByRole('button', { name: 'Clear Robin from this tablet…' }).click();
  await data.getByRole('button', { name: 'Yes, clear Robin' }).click();
  await expect(data.getByRole('status')).toHaveText("Robin's practice is cleared from this tablet.");
  await expect(data).toContainText('Nickname: Robin.');
  expect(actions).toEqual([]);
  expect(await left(page)).toEqual([...kept('l-sam'), ...kept('l-kit'), ...OTHERS].sort());
});

for (const [button, confirm, sent] of [
  ['Delete only my Blue Eel data', 'Yes, delete my Blue Eel data', 'delete_account'],
  ['Delete my account', 'Delete my account', 'account delete'],
]) {
  test(`${button} clears the learners it deletes, and keeps a shared one's practice @eval:delete-clears-the-tablet`, async ({ page }) => {
    const actions = await mock(page);
    await open(page, '/account');
    await page.getByRole('button', { name: button }).click();
    await expect(page.getByText('Another tablet keeps its copy')).toBeVisible();
    await page.getByRole('button', { name: confirm }).click();
    await expect.poll(() => actions).toEqual([sent]);
    // Retried, because one of them signs out, which leaves the page.
    await expect(async () => {
      expect(await left(page)).toEqual([...kept('l-kit'), ...OTHERS].sort());
    }).toPass({ timeout: 15_000 });
  });
}
