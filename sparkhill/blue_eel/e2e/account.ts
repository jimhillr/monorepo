import type { Page } from '@playwright/test';

/**
 * The API Worker's answer to "who is this account" (`GET /api/me`,
 * src/account.rs, sparkhill decision 0008 item 3), mocked: after the one
 * sign-in, Blue Eel asks it once and builds the header's chip from the
 * roles it lists. `roles` is read on every call, so a test can change it.
 */

const API = 'https://api.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};

export interface AccountMock {
  sub?: string;
  email?: string;
  roles: () => string[];
  waiting?: Record<string, number>;
}

/** Answers `GET /api/me` for the account `mock` describes. */
export async function mockAccount(page: Page, mock: AccountMock): Promise<void> {
  await page.route(`${API}/me`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill({
      status: 200,
      headers: { ...CORS, 'content-type': 'application/json' },
      body: JSON.stringify({
        sub: mock.sub ?? 'auth0|adult',
        email: mock.email ?? 'pat@example.com',
        roles: mock.roles(),
        waiting: mock.waiting ?? {},
      }),
    });
  });
}
