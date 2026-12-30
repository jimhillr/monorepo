import { mockAccount } from './account';
import { expect, sitePolicy, test, type Page, type Request } from './csp';
import { AUTH0, mock } from './learner-session';

/**
 * Who signed in is on the page before the app has downloaded (PERF-304,
 * SPRK-013): public/assets/first-answer.js swaps the sign-in's code and asks
 * our API as the page opens, and the app takes both answers over. These hold
 * back everything else, the app and any telemetry too, and the answer still
 * has to be there.
 */
const API = 'https://api.blue-eel.jimhillr.com';
const WORDS = "You're signed in. Opening your page…";
const SESSION = 'blueeel.learner_session';

// The file a page asks for and the way it's answered are simulated; a live
// site would be asked with a code nobody has.
const base = process.env.BASE_URL;
test.skip(!!base && !/^http:\/\/(localhost|127\.0\.0\.1)/.test(base), 'mocks a sign-in on a local build');

/** Comes back from a sign-in this tab began on `back`; `kept` is on the device. */
async function comeBack(page: Page, back = '/', kept: Record<string, string> = {}): Promise<Request[]> {
  const asked: Request[] = [];
  page.on('request', (request) => {
    const { origin } = new URL(request.url());
    if ((origin === AUTH0 || origin === API) && request.method() !== 'OPTIONS') asked.push(request);
  });
  await page.addInitScript(
    ([pending, keep]) => {
      if (!location.search.includes('state=s1') || sessionStorage.getItem('test.came_back')) return;
      sessionStorage.setItem('test.came_back', '1');
      sessionStorage.setItem('blueeel.guardian_sign_in', pending);
      for (const [key, value] of Object.entries(JSON.parse(keep) as Record<string, string>)) localStorage.setItem(key, value);
    },
    [JSON.stringify({ state: 's1', verifier: 'v'.repeat(43), back }), JSON.stringify(kept)] as const,
  );
  // `dx serve` prerenders nothing: the parts of the built page this is about
  // are put where release puts them.
  if (!base) {
    const copy =
      '<div class="shell"><header class="app-header"><div class="app-header-row"><a class="brand" href="/">Blue Eel</a>' +
      '<div class="actor"><button class="actor-chip" disabled><span class="actor-circle">G</span><span class="actor-words">' +
      '<span class="actor-role">This device</span><span class="actor-name">Guest</span></span></button></div></div></header>' +
      '<div class="shell-body"><aside class="rail"><a href="/sign-in">Sign in</a></aside>' +
      '<main class="app-main"><h2>Writing made simple!</h2></main></div></div>';
    await page.route(/:8080\/(\?.*)?$/, async (route) => {
      const response = await route.fetch();
      const html = await response.text();
      const filled = html.replace('<div id="first-paint"></div>', `<div id="first-paint">${copy}</div>`);
      expect(filled).not.toBe(html);
      await route.fulfill({ response, body: filled, headers: { ...response.headers(), 'content-security-policy': sitePolicy() } });
    });
  }
  return asked;
}

const open = (page: Page, address = '/?state=s1&code=c1') => page.goto(address, { waitUntil: 'commit' });
const paths = (asked: Request[]) => asked.map((r) => `${r.method()} ${new URL(r.url()).pathname}`);
const FIRST = ['POST /oauth/token', 'POST /api/me'];
/** Whom the header names, in the built page or the app. */
const chip = (page: Page, root: string) =>
  Promise.all(['role', 'name', 'circle'].map((part) => page.locator(`${root} .app-header .actor-${part}`).first().textContent()));

/** Holds requests for `pattern` back until the returned function is called. */
async function hold(page: Page, pattern: string | RegExp): Promise<() => void> {
  let release!: () => void;
  const held = new Promise<void>((resolve) => (release = resolve));
  await page.route(pattern, async (route) => {
    await held;
    await route.fallback();
  });
  return release;
}

/** Everything but the sign-in and the question: the app, and any telemetry. */
async function nothingElse(page: Page) {
  await page.route('**/*.wasm', () => {});
  await page.route(/\/(api|v1)\/(?!me$)/, () => {});
}

test.afterEach(async ({ page }) => {
  await page.unrouteAll({ behavior: 'ignoreErrors' });
});

test.describe('The first answer', { tag: ['@perf', '@req:SPRK-013'] }, () => {
  test('names who signed in while the app and the telemetry never arrive @eval:first-answer-in-time', async ({ page }) => {
    await mock(page);
    await nothingElse(page);
    const asked = await comeBack(page);
    await open(page);
    await expect(page.getByRole('status')).toHaveText(WORDS);
    expect(await chip(page, '#first-paint')).toEqual(['Guardian', 'Grown-up', 'G']);
    await expect(page.getByRole('link', { name: 'Sign in' })).toHaveCount(0);
    await expect(page.getByText('Writing made simple!').filter({ visible: true })).toHaveCount(0);

    // One request each, of kinds a browser sends without asking first.
    expect(paths(asked)).toEqual(FIRST);
    const [token, me] = await Promise.all(asked.map((r) => r.allHeaders()));
    expect(token['content-type']).toMatch(/^application\/x-www-form-urlencoded/);
    expect(me['content-type']).toMatch(/^text\/plain/);
    expect(me['authorization']).toBeUndefined();
    expect(asked[1].postData()).toBe('token-c1');
    // The token stays out of what the browser keeps.
    const kept = await page.evaluate(() => JSON.stringify([{ ...localStorage }, { ...sessionStorage }, document.cookie]));
    expect(kept).not.toContain('token-c1');
  });

  for (const { roles, picked, says } of [
    { roles: ['guardian'], says: ['Guardian', 'Grown-up', 'G'] },
    { roles: ['admin', 'expert', 'guardian'], says: ['Admin', 'pat@example.com', 'P'] },
    { roles: ['expert', 'guardian'], picked: 'Guardian', says: ['Guardian', 'Grown-up', 'G'] },
    { roles: ['educator'], says: ['Educator', 'pat@example.com', 'P'] },
    { roles: [], says: ['Signed in', 'pat@example.com', 'P'] },
  ] as { roles: string[]; picked?: string; says: string[] }[]) {
    test(`is what the app says too, and is asked once: ${roles.join(', ') || 'no role'}${picked ? `, ${picked} picked` : ''}`, async ({ page }) => {
      await mock(page);
      await mockAccount(page, { roles: () => roles });
      const app = await hold(page, '**/*.wasm');
      const asked = await comeBack(page, '/account', picked ? { 'blueeel.role': picked } : {});
      await open(page);
      await expect(page.locator('#first-paint .signing-in')).toHaveText(WORDS);
      expect(await chip(page, '#first-paint')).toEqual(says);
      app();
      await expect(page).toHaveURL(/\/account$/);
      await expect(page.locator('#main').getByRole('main')).toContainText('Signed in as pat@example.com.');
      await expect(page.locator('#first-paint .shell')).toHaveCount(0);
      expect(await chip(page, '#main')).toEqual(says);
      expect(paths(asked).filter((p) => /token|\/me$/.test(p))).toEqual(FIRST);
      // The app has taken both answers, and the page holds neither.
      expect(await page.evaluate(() => (window as any).blueEelFirst)).toEqual({ boot: null, me: null });
    });
  }

  test("names no adult on a device with a learner's session, and asks nothing before the app", async ({ page }) => {
    await mock(page);
    await nothingElse(page);
    const session = JSON.stringify({ learner: 'l-robin', ends_at: 1 });
    const asked = await comeBack(page, '/', { [SESSION]: session });
    await open(page);
    await expect.poll(() => paths(asked)).toEqual([FIRST[0]]);
    await page.waitForTimeout(1_000);
    expect(paths(asked)).toEqual([FIRST[0]]);
    await expect(page.getByText(WORDS)).toHaveCount(0);
    await expect(page.locator('html')).not.toHaveAttribute('data-signed-in');
  });

  test('sends nothing unless this tab began a sign-in', async ({ page }) => {
    await mock(page);
    await nothingElse(page);
    const asked = await comeBack(page);
    for (const address of ['/', '/?practice=b', '/?state=other&code=c1']) {
      await open(page, address);
      await page.waitForLoadState('domcontentloaded');
      await page.waitForTimeout(500);
    }
    expect(paths(asked)).toEqual([]);
  });

  test('leaves an answer that never came to the app, which asks again', async ({ page }) => {
    await mock(page);
    let first = true;
    await page.route(`${API}/api/me`, async (route) => {
      if (!first || route.request().method() === 'OPTIONS') return route.fallback();
      first = false;
      await route.abort('internetdisconnected');
    });
    const asked = await comeBack(page, '/account');
    await open(page);
    await expect(page.locator('#main').getByRole('main')).toContainText('Signed in as pat@example.com.');
    expect(paths(asked).filter((p) => p.endsWith('/me'))).toEqual(['POST /api/me', 'GET /api/me']);
  });

  /**
   * PERF-302: a quarter of the processor, and a link of 1.6 Mbps and 150 ms.
   * Chromium doesn't slow requests a test answers, so `slowLink` does.
   */
  test('shows within 2.5 seconds on a slow phone @eval:first-answer-in-time', async ({ page, browserName }) => {
    test.skip(browserName !== 'chromium', 'slows the processor through Chromium');
    await mock(page);
    await comeBack(page);
    await slowLink(page);
    const phone = await page.context().newCDPSession(page);
    await phone.send('Emulation.setCPUThrottlingRate', { rate: 4 });
    const from = Date.now();
    await open(page);
    await page.locator('#first-paint .signing-in').waitFor({ timeout: 20_000 });
    const at = Date.now() - from;
    console.log(`who signed in, on a slow phone: ${at} ms`);
    expect(at).toBeLessThan(2_500);
  });
});

const TRIP_MS = 150;
const BYTES_PER_MS = 200; // 1.6 Mbps
/** The app as we ship it, compressed (2026-12-30). */
const APP_BYTES = 576_000;

/** Answers the page's files, Auth0 and our API as fast as a weak phone gets them. */
async function slowLink(page: Page): Promise<void> {
  const { gzipSync } = await import('node:zlib');
  const { setTimeout: sleep } = await import('node:timers/promises');
  let free = 0;
  // One trip to ask, then the bytes in turn. A first request to a server
  // needs three more trips: its name, the connection and the encryption.
  let met = false;
  const asks = () => {
    const arrival = Date.now() + (met ? 0 : 3 * TRIP_MS) + TRIP_MS;
    met = true;
    return async (bytes: number) => {
      free = Math.max(free, arrival) + bytes / BYTES_PER_MS;
      await sleep(Math.max(0, free - Date.now()));
    };
  };
  const site = new URL(base ?? 'http://localhost:8080').origin;
  await page.route(`${site}/**`, async (route) => {
    const url = new URL(route.request().url());
    // Counted from the request, so the test's own work isn't the link's.
    const arrives = asks();
    try {
      if (url.pathname.endsWith('.wasm')) {
        await arrives(APP_BYTES);
        return await route.abort();
      }
      // The dev build's own files are many times the size of the ones we ship.
      const response = await route.fetch();
      const body = await response.body();
      await arrives(Math.min(url.pathname.endsWith('.woff2') ? body.length : gzipSync(body).length, 25_000));
      // `dx serve`'s home page still needs its copy (comeBack).
      if (!base && url.pathname === '/') return await route.fallback();
      await route.fulfill({ response, body });
    } catch {
      // The test ended while this file was still loading.
    }
  });
  // Auth0's connection is new. Ours opens beside it (`preconnect`), so it is
  // ready by the time there is a token. Each answer takes the server 100 ms.
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    await sleep(4 * TRIP_MS + 100);
    await route.fallback();
  });
  await page.route(`${API}/api/me`, async (route) => {
    const ready = await page.locator(`link[rel=preconnect][href="${API}"]`).count();
    await sleep((ready ? 1 : 4) * TRIP_MS + 100);
    await route.fallback();
  });
}
