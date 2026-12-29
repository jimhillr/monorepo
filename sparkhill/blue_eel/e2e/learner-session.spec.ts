import { expect, test, type Page } from './csp';
import { mockAccount } from './account';
import { goToView } from './settings-panel';
import { doubleTheText, spills } from './text-size';
import { trace } from './trace';

/**
 * A guardian's timed learner session (src/learner_session.rs, sparkhill
 * decision 0006 item 4) with Auth0 and the API Worker mocked: the
 * guardian signs in, the learner taps their picture, guardian features stay
 * locked (even across a reload) until the guardian signs in again, and the
 * whole session signs out on time.
 *
 * The feature ships off; debug builds turn it on with a localStorage key that
 * release builds never read.
 */

const AUTH0 = 'https://account.jimhillr.com';
const WORKER = 'https://api.blue-eel.jimhillr.com/api/learner/session';
const START = new Date('2026-12-14T16:00:00Z');
/** The mocks answer only this page's own origin, as Auth0 and the Worker do. */
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};

/** What the mocks saw. */
interface Seen {
  authorize: URL[];
  worker: { method: string; body: string | null; auth: string | null }[];
  logouts: number;
}

async function mock(page: Page, guardianOf = ['l-robin'], shares = false): Promise<Seen> {
  const seen: Seen = { authorize: [], worker: [], logouts: 0 };
  await page.clock.install({ time: START });
  await page.addInitScript(() => localStorage.setItem('blueeel.dev.guardian', 'on'));
  await mockAccount(page, { roles: () => ['guardian'] });

  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    seen.authorize.push(url);
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', `code-${seen.authorize.length}`);
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const sent = route.request().postDataJSON();
    expect(sent.grant_type).toBe('authorization_code');
    expect(sent.code_verifier).toMatch(/^[A-Za-z0-9_-]{43}$/);
    await route.fulfill({
      status: 200,
      headers: { ...CORS, 'content-type': 'application/json' },
      body: JSON.stringify({ access_token: `token-${sent.code}`, token_type: 'Bearer', expires_in: 3600 }),
    });
  });
  await page.route(`${AUTH0}/oidc/logout**`, async (route) => {
    seen.logouts += 1;
    const back = new URL(route.request().url()).searchParams.get('post_logout_redirect_uri') ?? '/';
    await route.fulfill({ status: 302, headers: { location: `${back}/` } });
  });
  await page.route(WORKER, async (route) => {
    const request = route.request();
    if (request.method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    seen.worker.push({ method: request.method(), body: request.postData(), auth: request.headers()['authorization'] ?? null });
    const json = (status: number, body: unknown) =>
      route.fulfill({ status, headers: { ...CORS, 'content-type': 'application/json' }, body: JSON.stringify(body) });
    if (request.method() === 'GET') {
      const all = [
        { id: 'l-robin', nickname: 'Robin', avatar: 'otter' },
        { id: 'l-sky', nickname: 'Sky', avatar: 'owl' },
      ];
      return json(200, { learners: all.filter((l) => guardianOf.includes(l.id)), lengths: [15, 30, 45, 60], running: [] });
    }
    const action = request.postDataJSON();
    if (action.action === 'start') {
      const now = Math.floor((await page.evaluate(() => Date.now())) / 1000);
      return json(200, { learner: action.learner, ends_at: now + action.minutes * 60, shares });
    }
    return json(200, { learner: action.learner, ended: true });
  });
  return seen;
}

/**
 * Signs a guardian in from Start a session, which the sign-in comes back to
 * (sparkhill decision 0008 item 9), and starts `learner`'s session on the
 * letters, or on `practice`.
 */
async function startSession(
  page: Page,
  minutes: string,
  learner = 'Robin',
  practice?: { sequence: string; technique: string },
) {
  await page.goto('/session');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  const form = page.getByRole('region', { name: 'Start a session' });
  await expect(form.getByRole('button', { name: 'Start', exact: true })).toBeVisible();
  await form.getByRole('radio', { name: learner, exact: true }).check();
  await form.getByRole('radio', { name: `${minutes} minutes` }).check();
  if (practice) {
    await form.getByRole('textbox', { name: 'Sequence' }).fill(practice.sequence);
    await form.getByRole('combobox', { name: 'Technique' }).selectOption(practice.technique);
  }
  await form.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(form).toBeHidden();
}

/** The header while a learner practices, or the bar once a guardian is back. */
const bar = (page: Page) => page.getByRole('region', { name: 'Learner session' });
/** The header's chip, which names the learner. */
const chip = (page: Page) => page.locator('.actor-chip');

test('a guardian starts a timed session; it stays locked and signs out on time', async ({ page }) => {
  const seen = await mock(page);
  await startSession(page, '15');

  // Every sign-in asks for the password again, and the code left the address.
  expect(seen.authorize[0].searchParams.get('prompt')).toBe('login');
  expect(seen.authorize[0].searchParams.get('max_age')).toBe('0');
  expect(seen.authorize[0].searchParams.get('code_challenge_method')).toBe('S256');
  expect(new URL(page.url()).search).toBe('');
  const start = seen.worker.find((c) => c.method === 'POST');
  expect(JSON.parse(start?.body ?? '{}')).toEqual({ action: 'start', learner: 'l-robin', minutes: 15 });
  expect(start?.auth).toBe('Bearer token-code-1');

  await expect(chip(page)).toContainText('Robin');
  await expect(bar(page)).toContainText('15 minutes left');
  // Guardian features are locked, and a reload doesn't unlock them.
  await expect(page.locator('a[href="/settings"]')).toHaveCount(0);
  await page.reload();
  await expect(chip(page)).toContainText('Robin');
  await expect(page.locator('a[href="/settings"]')).toHaveCount(0);

  await page.clock.fastForward('10:00');
  await expect(bar(page)).toContainText('5 minutes left');

  // Time's up: the session ends and the guardian is signed out at Auth0.
  await page.clock.fastForward('05:01');
  await expect.poll(() => seen.logouts).toBe(1);
  await expect(page.locator('a[href="/settings"]')).toHaveCount(1);
  await expect(bar(page)).toHaveCount(0);
  expect(await page.evaluate(() => localStorage.getItem('blueeel.learner_session'))).toBeNull();
});

/** From now on the Worker answers `status` to `action`, as once a guardian paused or deleted the learner on another device. */
async function refuse(page: Page, action: string, status: number, error: string): Promise<string[]> {
  const asked: string[] = [];
  await page.route(WORKER, async (route) => {
    const body = route.request().method() === 'POST' ? route.request().postDataJSON() : {};
    if (body.action !== action) return route.fallback();
    asked.push(route.request().postData() ?? '');
    await route.fulfill({
      status,
      headers: { ...CORS, 'content-type': 'application/json' },
      body: JSON.stringify({ error }),
    });
  });
  return asked;
}

for (const [what, status, error] of [
  ['paused', 403, 'a guardian paused this learner'],
  ['deleted', 404, "that isn't one of your learners"],
] as const) {
  test(`a learner ${what} on another device stops practicing on this tablet`, async ({ page }) => {
    const seen = await mock(page);
    await startSession(page, '45');
    // While the Worker says the session may go on, it does.
    await page.clock.fastForward('03:01');
    const checks = () => seen.worker.filter((c) => c.body?.includes('"check"'));
    await expect.poll(() => checks().length).toBe(1);
    expect(JSON.parse(checks()[0].body ?? '{}')).toEqual({ action: 'check', learner: 'l-robin' });
    await expect(chip(page)).toContainText('Robin');
    expect(seen.logouts).toBe(0);

    const asked = await refuse(page, 'check', status, error);
    await page.clock.fastForward('03:01');
    await expect.poll(() => asked.length).toBe(1);
    await expect.poll(() => seen.logouts).toBe(1);
    await expect(page.locator('.session-ended')).toBeVisible();
    await expect(page.locator('body')).not.toContainText('Robin');
    expect(await page.evaluate(() => localStorage.getItem('blueeel.learner_session'))).toBeNull();
  });
}

test('a refused tracing of a paused learner ends the session without waiting for the next check', async ({ page }) => {
  const seen = await mock(page, ['l-robin'], true);
  await startSession(page, '15');
  const refused = await refuse(page, 'practice', 403, 'a guardian paused this learner');
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.locator('main b')).toHaveText('b');
  await trace(page);
  await expect.poll(() => refused.length).toBe(1);
  await expect.poll(() => seen.logouts).toBe(1);
  await expect(page.locator('.session-ended')).toBeVisible();
});

test('a tablet that is offline or signed out keeps its session to the end', async ({ page }) => {
  const seen = await mock(page);
  await startSession(page, '15');
  const asked = await refuse(page, 'check', 401, 'sign in again');
  await page.clock.fastForward('03:01');
  await expect.poll(() => asked.length).toBe(1);
  await page.context().setOffline(true);
  await page.clock.fastForward('03:01');
  await expect(bar(page)).toContainText('9 minutes left');
  await expect(chip(page)).toContainText('Robin');
  expect(seen.logouts).toBe(0);
});

test('the learner\'s header holds doubled text on a phone', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await doubleTheText(page);
  await mock(page);
  await startSession(page, '15');
  await expect(bar(page)).toContainText('15 minutes left');
  expect(await spills(page, ['.session-time', '.grown-up', '.actor-chip'])).toEqual([]);
});

test('only signing in again turns guardian features back on', async ({ page }) => {
  const seen = await mock(page);
  await startSession(page, '30');

  await bar(page).getByRole('button', { name: 'Grown-up' }).click();
  await expect(bar(page)).toContainText('Guardian features are on');
  expect(seen.authorize).toHaveLength(2);
  expect(seen.authorize[1].searchParams.get('prompt')).toBe('login');
  await expect(page.locator('a[href="/learners"]')).toHaveCount(1);

  await bar(page).getByRole('button', { name: 'Lock and hand back' }).click();
  await expect(chip(page)).toContainText('Robin');
  await expect(page.locator('a[href="/learners"]')).toHaveCount(0);
});

test('Grown-up signs the adult in fully, and Your account opens @eval:grown-up-signs-in-fully', async ({ page }) => {
  const seen = await mock(page);
  await startSession(page, '30');
  await bar(page).getByRole('button', { name: 'Grown-up' }).click();
  await expect(bar(page)).toContainText('Guardian features are on');
  await expect(page).toHaveURL(/\/learners$/);

  // The menu knows who signed in, and Your account asks for no other sign-in.
  await chip(page).click();
  await expect(chip(page)).toContainText('Guardian');
  await page.getByRole('link', { name: 'Your account' }).click();
  await expect(page.getByRole('main')).toContainText('Signed in as pat@example.com.');
  await expect(page.getByRole('button', { name: 'Delete my account' })).toBeVisible();
  expect(seen.authorize).toHaveLength(2);

  // Handed back, the learner has practice in front of them and nothing of
  // the adult's, whatever Back opens.
  await expect(bar(page)).toContainText('30 minutes left');
  await bar(page).getByRole('button', { name: 'Lock and hand back' }).click();
  await expect(chip(page)).toContainText('Robin');
  await expect(page.locator('.btn-begin')).toBeVisible();
  await page.goBack();
  await expect(chip(page)).toContainText('Robin');
  await expect(page.locator('body')).not.toContainText('pat@example.com');
  await expect(page.getByRole('button', { name: /Delete/ })).toHaveCount(0);
});

test('a tablet handed back before the account is read shows nothing of the adult', async ({ page }) => {
  await mock(page);
  await startSession(page, '30');
  // The next answer about the account waits until the learner is back.
  let answer = () => {};
  const handedBack = new Promise<void>((done) => (answer = done));
  await page.route('**/api/me', async (route) => {
    if (route.request().method() === 'GET') await handedBack;
    await route.fallback();
  });
  await bar(page).getByRole('button', { name: 'Grown-up' }).click();
  await bar(page).getByRole('button', { name: 'Lock and hand back' }).click();
  await expect(chip(page)).toContainText('Robin');
  const read = page.waitForResponse((r) => r.url().endsWith('/api/me') && r.request().method() === 'GET');
  answer();
  await (await read).finished();
  await expect(page.locator('.btn-begin')).toBeVisible();
  await expect(chip(page)).toContainText('Robin');
  await expect(page).toHaveURL(/\/$/);
});

/** The learner has the letters in front of them, ready to start. */
async function onPractice(page: Page) {
  await expect(page).toHaveURL(/\/letter$/);
  await expect(page.getByRole('button', { name: 'Start', exact: true })).toBeVisible();
  await expect(page.locator('.practice-canvas')).toBeVisible();
}

test('Back during a session keeps the learner on their practice', async ({ page }) => {
  await mock(page);
  await page.goto('/session');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  const form = page.getByRole('region', { name: 'Start a session' });
  await expect(form).toBeVisible();
  // The grown-up looks around before handing the tablet over.
  await goToView(page, /Data/);
  await goToView(page, /My learners/);
  await goToView(page, /Start a session/);
  await form.getByRole('radio', { name: 'Robin', exact: true }).check();
  await form.getByRole('button', { name: 'Start', exact: true }).click();
  await onPractice(page);
  await page.getByRole('button', { name: 'Start', exact: true }).click();
  await trace(page);
  await expect(page.locator('main b')).toHaveText('c');

  // Each Back would open one of the grown-up's pages.
  for (let back = 0; back < 3; back += 1) {
    await page.goBack();
    await onPractice(page);
    await expect(chip(page)).toContainText('Robin');
  }
  // They carry on at the letter they had reached.
  await page.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(page.locator('main b')).toHaveText('c');

  // An address typed or kept from before does the same.
  await page.goto('/learners');
  await onPractice(page);
  await expect(chip(page)).toContainText('Robin');
});

test('Back during a session never opens the adult\'s account', async ({ page }) => {
  await mock(page);
  await page.goto('/account');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.getByRole('button', { name: 'Delete my account' })).toBeVisible();
  await goToView(page, /Start a session/);
  const form = page.getByRole('region', { name: 'Start a session' });
  await form.getByRole('radio', { name: 'Robin', exact: true }).check();
  await form.getByRole('radio', { name: '15 minutes' }).check();
  await form.getByRole('button', { name: 'Start', exact: true }).click();
  await expect(page).toHaveURL(/\/letter$/);
  await page.goBack();
  await onPractice(page);
  await page.goBack();
  await onPractice(page);
  await expect(chip(page)).toContainText('Robin');
  await expect(page.locator('body')).not.toContainText('pat@example.com');
  await expect(page.getByRole('button', { name: /Delete/ })).toHaveCount(0);
});

test('ending the session early tells the server and signs out', async ({ page }) => {
  const seen = await mock(page);
  await startSession(page, '45');
  await bar(page).getByRole('button', { name: 'Grown-up' }).click();
  await bar(page).getByRole('button', { name: 'End session now' }).click();
  await expect.poll(() => seen.logouts).toBe(1);
  const end = seen.worker.filter((c) => c.method === 'POST').map((c) => JSON.parse(c.body ?? '{}'));
  expect(end.at(-1)).toEqual({ action: 'end', learner: 'l-robin' });
  await expect(bar(page)).toHaveCount(0);
});

test('another adult signing in cannot unlock', async ({ page }) => {
  const seen = await mock(page);
  await startSession(page, '15');
  // The next sign-in is an adult who isn't Robin's guardian.
  await page.unroute(WORKER);
  await page.route(WORKER, (route) =>
    route.request().method() === 'OPTIONS'
      ? route.fulfill({ status: 204, headers: CORS })
      : route.fulfill({
          status: 200,
          headers: { ...CORS, 'content-type': 'application/json' },
          body: JSON.stringify({ learners: [], lengths: [15, 30, 45, 60], running: [] }),
        }),
  );
  await bar(page).getByRole('button', { name: 'Grown-up' }).click();
  await expect(page.locator('.session-problem')).toContainText("Only one of Robin's guardians can turn guardian features back on.");
  await expect(page.locator('a[href="/settings"]')).toHaveCount(0);
  expect(seen.authorize).toHaveLength(2);
});

test('two learners sharing a tablet keep their own progress', async ({ page }) => {
  const seen = await mock(page, ['l-robin', 'l-sky']);
  // Start a session opens the letters itself (sparkhill decision 0007).
  const begin = async () => {
    await expect(page).toHaveURL(/\/letter$/);
    await page.getByRole('button', { name: 'Start' }).click();
  };
  const endSession = async (logouts: number) => {
    await page.goto('/');
    await bar(page).getByRole('button', { name: 'Grown-up' }).click();
    await bar(page).getByRole('button', { name: 'End session now' }).click();
    await expect.poll(() => seen.logouts).toBe(logouts);
    // Auth0's logout redirects back here: wait until the page it opens says
    // the session is over, or the next page.goto is cut off by the redirect.
    // Its load state can't say so: until the browser swaps the pages, that
    // is still the old page's, which loaded long ago.
    await expect(page.locator('.session-ended')).toBeVisible();
  };

  // Robin traces b right and moves on to c.
  await startSession(page, '30', 'Robin');
  await begin();
  await expect(page.locator('main b')).toHaveText('b');
  await trace(page);
  await expect(page.locator('main b')).toHaveText('c');
  await endSession(1);

  // Sky, on the same tablet, starts at b.
  await startSession(page, '30', 'Sky');
  await begin();
  await expect(page.locator('main b')).toHaveText('b');
  await endSession(2);

  // Robin carries on at c, kept by Robin's ID, not by any typed name.
  await startSession(page, '30', 'Robin');
  await begin();
  await expect(page.locator('main b')).toHaveText('c');
  const keys = await page.evaluate(() => Object.keys(localStorage));
  expect(keys).toContain('blueeel.progress.letter.@l-robin');
  expect(keys.some((k) => k.startsWith('blueeel.progress.letter.Standard'))).toBe(false);
});

test.describe("a session's letters go when it ends", () => {
  // What a parent saved in Practice settings, before anyone's session.
  const OWN = { 'blueeel.sequence': 'c, a', 'blueeel.technique': 'Freeform' };

  /** Robin's session on b and d with Pattern, on a tablet set to OWN. */
  async function sessionOnOtherLetters(page: Page) {
    await page.goto('/');
    await page.evaluate((own) => {
      for (const [key, value] of Object.entries(own)) localStorage.setItem(key, value);
    }, OWN);
    await startSession(page, '15', 'Robin', { sequence: 'b, d', technique: 'Pattern' });
    await practices(page, 'b', 'Pattern');
  }

  /** The letter practice opens on `letter`, with `technique`. */
  async function practices(page: Page, letter: string, technique: string) {
    await expect(page).toHaveURL(/\/letter$/);
    await page.getByRole('button', { name: 'Start' }).click();
    await expect(page.locator('main b')).toHaveText(letter);
    const place = () =>
      page.evaluate(() =>
        Object.keys(localStorage)
          .filter((k) => k.startsWith('blueeel.place.'))
          .map((k) => JSON.parse(localStorage.getItem(k) ?? '{}').round),
      );
    await expect.poll(place).toContain(technique);
  }

  /** The next person, with no account, practices what the parent saved. */
  async function theTabletsOwnAreBack(page: Page) {
    const kept = await page.evaluate((keys) => keys.map((k) => [k, localStorage.getItem(k)]), Object.keys(OWN));
    expect(Object.fromEntries(kept)).toEqual(OWN);
    await page.goto('/letter');
    await practices(page, 'c', 'Freeform');
  }

  test('when the time is up', async ({ page }) => {
    const seen = await mock(page);
    await sessionOnOtherLetters(page);
    await page.clock.fastForward('15:01');
    await expect.poll(() => seen.logouts).toBe(1);
    await expect(page.locator('.session-ended')).toBeVisible();
    await theTabletsOwnAreBack(page);
  });

  test('with End session now', async ({ page }) => {
    const seen = await mock(page);
    await sessionOnOtherLetters(page);
    await bar(page).getByRole('button', { name: 'Grown-up' }).click();
    await bar(page).getByRole('button', { name: 'End session now' }).click();
    await expect.poll(() => seen.logouts).toBe(1);
    await expect(page.locator('.session-ended')).toBeVisible();
    await theTabletsOwnAreBack(page);
  });

  test('after a reload, which keeps the letters until then', async ({ page }) => {
    const seen = await mock(page);
    await sessionOnOtherLetters(page);
    await page.reload();
    await practices(page, 'b', 'Pattern');
    // The tablet is off when the time is up, and opened again later.
    await page.goto('about:blank');
    await page.clock.setSystemTime(new Date(START.getTime() + 20 * 60 * 1000));
    await page.goto('/');
    await expect.poll(() => seen.logouts).toBe(1);
    await expect(page.locator('.session-ended')).toBeVisible();
    await theTabletsOwnAreBack(page);
  });
});

test('the Back button after signing out never shows the adult signed in', async ({ page }) => {
  await mock(page);
  await page.goto('/session');
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(chip(page)).toContainText('Guardian');

  // Auth0 answers with no page here, so this one stays to be looked at.
  let leaving = false;
  await page.route(`${AUTH0}/oidc/logout**`, async (route) => {
    leaving = true;
    await route.fulfill({ status: 204 });
  });
  await chip(page).click();
  await page.getByRole('button', { name: 'Sign out' }).first().click();
  await expect.poll(() => leaving).toBe(true);

  // The browser's own page cache is off in these tests, so send the events
  // it sends: the page is put away, then Back brings it out of memory.
  await page.evaluate(() => {
    dispatchEvent(new PageTransitionEvent('pagehide', { persisted: true }));
  });
  await expect(page.locator('body')).toBeHidden();
  await page.evaluate(() => {
    dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }));
  });
  await expect(chip(page)).toContainText('Guest');
});
