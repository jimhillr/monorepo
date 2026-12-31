import { expect, type Locator, type Page } from '@playwright/test';
import { goToView } from './settings-panel';

/**
 * An expert's sign-in with Auth0 and the experts' Worker mocked, as
 * guardian-mode.spec.ts mocks a guardian's: Blue Eel's one sign-in
 * (src/learner_session.rs, sparkhill decision 0008 item 3) swaps the code
 * for a token, then asks `/api/me` which roles the account holds
 * (src/account.rs). Every other call to the Worker answers an empty list.
 */

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://api.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};

/** Mocks Auth0 and the Worker for an expert named Ana (`admin` for Blue Eel's admin, `runwayBar` and `seasonal` for someone with that flag on). */
export async function mockExpert(page: Page, { admin = false, runwayBar = false, seasonal = false } = {}): Promise<void> {
  const sub = admin ? 'auth0|owner' : 'auth0|expert';
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', 'code-1');
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill({
      status: 200,
      headers: { ...CORS, 'content-type': 'application/json' },
      body: JSON.stringify({
        access_token: 'token-1',
        token_type: 'Bearer',
        expires_in: 3600,
      }),
    });
  });
  await page.route(`${API}/**`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const path = new URL(route.request().url()).pathname;
    const body =
      path === '/api/me'
        ? { sub, email: 'ana@example.com', roles: [admin ? 'admin' : 'expert'], waiting: admin ? { expert_requests: 2, attention: { support: { open: 1 }, answers: { open: 3 }, notes: { open: 0 }, feedback: { new: 4 }, access: { open: 2 } } } : {}, runway_bar: runwayBar, seasonal_touches: seasonal }
        : path === '/api/flags'
          ? FLAGS_PAGE
        : path === '/api/usage'
          ? USAGE
        : path === '/api/manage/agent-access'
          ? AGENT_ACCESS_PAGE
        : path === '/api/questions'
          ? { questions: [], may_close: admin }
        : path === '/api/start'
          ? START
        : path === '/api/tracings'
          ? { tracings: TRACINGS }
        : path === '/api/tracings/scorecard'
          ? SCORECARD
          : {};
    await route.fulfill({ status: 200, headers: { ...CORS, 'content-type': 'application/json' }, body: JSON.stringify(body) });
  });
  // The admin's Support and People's feedback inbox call Blue Eel's own
  // origin (user feedback phase 6, src/experts/views.rs): empty lists.
  await page.route(`${ORIGIN}/api/manage/**`, async (route) => {
    await route.fulfill({ status: 200, headers: { 'content-type': 'application/json' }, body: '[]' });
  });
}

/** A new expert's Start here, with nothing sent yet. */
const START = {
  questions: { open: 3, answered: 0 },
  letters: { version: 'v2', notes: 0 },
  tracings: { uploaded: 0, letters_done: 0, letters: 52 },
};

/** Eleven uploaded tracings of one letter, 7 right and 4 wrong. */
const TRACINGS = Array.from({ length: 11 }, (_, i) => ({
  id: `t${i}`,
  version: 'v2',
  aligned: false,
  expression: 'a',
  technique: 'Tracing',
  label: i < 7 ? 'right' : 'wrong',
  reason: i < 7 ? null : 'direction',
  at: 1797033600,
  state: 'new',
  yours: true,
}));

/** The scorecard of those, enough for the letter. */
const SCORECARD = {
  rows: [
    {
      version: 'v2',
      aligned: false,
      expression: 'a',
      right: 7,
      wrong: 4,
      points: { agreed: 7, wrong_passes: 3, wrong_misses: 1 },
      curves: { agreed: 10, wrong_passes: 1, wrong_misses: 0 },
    },
  ],
  waiting: 0,
};

/** The admin's Usage page: two days counted, and one crash. */
const USAGE = {
  today: { date: '2026-12-30', visitors: 31, visits: 40 },
  last_30_days: { visits: 1210, visitors_at_least: 96, visitors_at_most: 1004 },
  days: [
    { date: '2026-12-29', visitors: 96, visits: 118 },
    { date: '2026-12-28', visitors: 74, visits: 91 },
  ],
  adults: { last_30_days: 58, days: [{ date: '2026-12-29', adults: 57 }, { date: '2026-12-28', adults: 55 }] },
  crashes: [{ date: '2026-12-29', version: '0.1.0', page: 'sharing', place: 'src/grants.rs:88', times: 2 }],
};

/** The admin's Flags page as the Worker answers it: Blue Eel's one flag, off for everyone. */
const FLAGS_PAGE = {
  flags: [
    {
      key: 'learner_sharing',
      description: 'Learner sharing: guardians share practice with an expert or educator.',
      choices: ['off', 'on'],
      default: 'off',
      on: 'on',
      state: 'off',
      people: [],
    },
  ],
  people: [],
  history: [],
};

/** The admin's Agent access page: no agent asks, and one can read. */
const AGENT_ACCESS_PAGE = {
  request: null,
  grants: [
    {
      code: 'K7QM-2XWD',
      reason: 'What the experts say about the letter k',
      kinds: ['letter', 'answer'],
      since: '2026-09-24T09:00:00Z',
      expires_at: '2026-12-23T10:00:00Z',
    },
  ],
};

/** Signs in from the left bar's Sign in, which opens the expert's home (decision 0008 item 9). */
export async function signInAsExpert(page: Page, { admin = false, runwayBar = false, seasonal = false } = {}): Promise<void> {
  await mockExpert(page, { admin, runwayBar, seasonal });
  await goToView(page, /Sign in/);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.locator('.actor-role')).toHaveText(admin ? 'Admin' : 'Expert');
}

/** The Practice lab (src/experts/lab.rs). */
export function labPage(page: Page): Locator {
  return page.getByRole('region', { name: 'Practice lab' });
}

/** Opens the Practice lab from the left bar and waits for its modes. */
export async function openLab(page: Page): Promise<Locator> {
  await goToView(page, /Practice lab/);
  const lab = labPage(page);
  await expect(lab.getByRole('group', { name: 'For domain experts' })).toBeVisible();
  return lab;
}

/** Starts practice from the Practice lab and opens **Note on this practice** (src/experts/practice_note.rs). */
export async function openPracticeNote(page: Page): Promise<Locator> {
  await (await openLab(page)).getByRole('button', { name: 'Save and try it' }).click();
  await page.getByRole('button', { name: 'Start' }).click();
  await page.getByRole('button', { name: 'Note on this practice' }).click();
  const box = page.getByRole('dialog', { name: 'Note on this practice' });
  await expect(box.getByRole('button', { name: 'Send note' })).toBeVisible();
  return box;
}
