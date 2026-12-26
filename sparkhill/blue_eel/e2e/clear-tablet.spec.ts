import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, test, type Page } from './csp';
import { mockAccount } from './account';

/**
 * A guardian's learner leaves the tablet too (src/forget.rs, sparkhill
 * decision 0006 item 7): deleting the learner on Data, or everything Blue
 * Eel keeps on Your account, also removes the practice kept under the
 * learner's ID in this browser, and **Clear from this tablet** removes it
 * without deleting them. A class's learner leaves it the same way from My
 * class, or with the account of the school's only teacher. Auth0 and the API Worker are mocked; guardian-worker.spec.ts and
 * journey-school.spec.ts delete learners with the real one.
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

const json = (body: unknown) => ({
  status: 200,
  headers: { ...CORS, 'content-type': 'application/json' },
  body: JSON.stringify(body),
});

/** Mocks Auth0's sign-in for an adult with `role`. */
async function mockSignIn(page: Page, role: string): Promise<void> {
  await mockAccount(page, { roles: () => [role] });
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
}

/** Mocks Auth0 and the Worker for a guardian of [`LEARNERS`]; returns the actions the Worker was sent. */
async function mock(page: Page): Promise<string[]> {
  const actions: string[] = [];
  let learners = [...LEARNERS];
  await mockSignIn(page, 'guardian');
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

/**
 * Mocks Auth0 and the Worker for a teacher whose class has every one of
 * [`LEARNERS`], Kit claimed by a guardian, at a school with `educators`
 * teachers. `claim` has a guardian claim another at Blue Eel, which an open
 * page doesn't know yet.
 */
async function mockClass(page: Page, educators = 2): Promise<{ actions: string[]; claim: (id: string) => void }> {
  const actions: string[] = [];
  let learners = LEARNERS.map(({ id, nickname, avatar }) => ({ id, nickname, avatar, claimed: id === 'l-kit' }));
  let ended = false;
  await mockSignIn(page, 'educator');
  const answer = (path: string, reply: (action: { action: string; learner?: string } | null) => unknown) =>
    page.route(`https://api.blue-eel.jimhillr.com${path}`, async (route) => {
      const request = route.request();
      if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
      await route.fulfill(json(reply(request.method() === 'POST' ? request.postDataJSON() : null)));
    });
  const adult = { guardian: false, educator: true, confirmed_at: 1_797_033_600 };
  await answer('/api/guardian', (action) => {
    if (action) actions.push(action.action);
    if (action?.action === 'delete_account') ended = true;
    return { ...wire('guardians').page, adult, learners: [], code: null };
  });
  await answer('/api/account/deletion', (action) => {
    if (!action) return { state: 'open' };
    actions.push(`account ${action.action}`);
    ended = true;
    return { state: 'deleted', erase_at: Date.UTC(2027, 2, 23) };
  });
  await answer('/api/programs', () => ({ programs: [], learners: [] }));
  await answer('/v1/flags', () => ({ flags: { school_accounts: 'on' }, persona: null }));
  await answer('/api/schools', (action) => {
    if (action) actions.push(`${action.action} ${action.learner ?? ''}`.trim());
    if (action?.action === 'remove_learner') learners = learners.filter((l) => l.id !== action.learner);
    if (action?.action === 'end_school') ended = true;
    const { page: whole } = wire('schools');
    const [school] = whole.schools;
    const classes = [{ ...school.classes[0], learners }];
    return { ...whole, code: null, invite: null, progress: null, schools: ended ? [] : [{ ...school, educators, classes }] };
  });
  return { actions, claim: (id) => (learners = learners.map((l) => (l.id === id ? { ...l, claimed: true } : l))) };
}

/** Signs the adult in at `path`, on a tablet every learner and a guest practiced on. */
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

test('taking a learner out of a class clears their practice from the tablet, and only theirs @eval:delete-clears-the-tablet', async ({ page }) => {
  const { actions } = await mockClass(page);
  await open(page, '/class');
  const schools = page.getByRole('region', { name: 'Your schools' });
  await schools.getByRole('button', { name: 'Take out Robin' }).click();
  await expect(schools).toContainText('Another tablet keeps its copy');
  expect(await left(page)).toEqual(expect.arrayContaining(kept('l-robin')));
  await schools.getByRole('button', { name: 'Yes, take out Robin' }).click();
  await expect(schools).toContainText('Robin is out of the class.');
  await schools.getByRole('button', { name: 'Take out Kit' }).click();
  await schools.getByRole('button', { name: 'Yes, take out Kit' }).click();
  await expect(schools).toContainText('Kit is out of the class.');
  expect(actions).toEqual(['remove_learner l-robin', 'remove_learner l-kit']);
  expect(await left(page)).toEqual([...kept('l-sam'), ...kept('l-kit'), ...OTHERS].sort());
});

test('ending a school clears the learners it deletes, but not one claimed since the page opened @eval:delete-clears-the-tablet', async ({ page }) => {
  const { actions, claim } = await mockClass(page);
  await open(page, '/class');
  const schools = page.getByRole('region', { name: 'Your schools' });
  await schools.getByRole('button', { name: 'End Hill School' }).click();
  claim('l-sam');
  await schools.getByRole('button', { name: 'Yes, end Hill School' }).click();
  await expect(schools).toContainText('Hill School has ended.');
  expect(actions).toEqual(['end_school']);
  expect(await left(page)).toEqual([...kept('l-sam'), ...kept('l-kit'), ...OTHERS].sort());
});

test('a teacher clears one learner from the tablet and keeps them in the class @eval:delete-clears-the-tablet', async ({ page }) => {
  const { actions } = await mockClass(page);
  await open(page, '/class');
  const robin = page.getByRole('region', { name: 'Your schools' }).getByRole('listitem').filter({ hasText: 'Robin' });
  await robin.getByRole('button', { name: 'Clear Robin from this tablet…' }).click();
  await robin.getByRole('button', { name: 'Yes, clear Robin' }).click();
  await expect(robin.getByRole('status')).toHaveText("Robin's practice is cleared from this tablet.");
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

  test(`${button} clears the class of the school's only teacher, but not a learner claimed since the page opened @eval:delete-clears-the-tablet`, async ({ page }) => {
    const { actions, claim } = await mockClass(page, 1);
    await open(page, '/account');
    await expect(page.getByRole('button', { name: button })).toBeVisible();
    claim('l-sam');
    const reread = page.waitForResponse(
      async (r) => r.url().endsWith('/api/schools') && r.request().method() === 'GET' && (await r.text()).includes('"nickname":"Sam","avatar":"fox","claimed":true'),
    );
    await page.getByRole('button', { name: button }).click();
    await reread;
    // Lets the app take in the answer.
    await page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
    await expect(page.getByText('first open My class on that tablet')).toBeVisible();
    await page.getByRole('button', { name: confirm }).click();
    await expect.poll(() => actions).toEqual([sent]);
    await expect(async () => {
      expect(await left(page)).toEqual([...kept('l-sam'), ...kept('l-kit'), ...OTHERS].sort());
    }).toPass({ timeout: 15_000 });
  });

  test(`${button} keeps the class of a school with another teacher @eval:delete-clears-the-tablet`, async ({ page }) => {
    const { actions } = await mockClass(page);
    await open(page, '/account');
    await page.getByRole('button', { name: button }).click();
    await expect(page.getByRole('button', { name: confirm })).toBeVisible();
    await expect(page.getByText('on that tablet')).toHaveCount(0);
    await page.getByRole('button', { name: confirm }).click();
    await expect.poll(() => actions).toEqual([sent]);
    // Gone once the clearing is over, which for one of them leaves the page.
    await expect(page.getByRole('button', { name: confirm })).toHaveCount(0);
    await expect(async () => {
      expect(await left(page)).toEqual([...LEARNERS.flatMap((l) => kept(l.id)), ...OTHERS].sort());
    }).toPass({ timeout: 15_000 });
  });
}
