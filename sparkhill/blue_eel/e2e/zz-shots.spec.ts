import { test, expect, type Page } from '@playwright/test';
import { goToView } from './settings-panel';

const AUTH0 = 'https://account.jimhillr.com';
const API = 'https://api.blue-eel.jimhillr.com/api';
const CORS = {
  'access-control-allow-origin': '*',
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};
const BASE = process.env.SHOT_BASE ?? 'http://localhost:8080';
const WHEN = process.env.SHOT_WHEN ?? 'after';
const DEC_20 = 1797724800;

async function mock(page: Page, me: object, request: object, access?: object) {
  await page.route(`${AUTH0}/authorize**`, async (route) => {
    const url = new URL(route.request().url());
    const back = new URL(url.searchParams.get('redirect_uri') ?? '/');
    back.searchParams.set('code', 'code-1');
    back.searchParams.set('state', url.searchParams.get('state') ?? '');
    await route.fulfill({ status: 302, headers: { location: back.toString() } });
  });
  await page.route(`${AUTH0}/oauth/token`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    await route.fulfill({ status: 200, headers: { ...CORS, 'content-type': 'application/json' }, body: JSON.stringify({ access_token: 't', token_type: 'Bearer', expires_in: 3600 }) });
  });
  await page.route(`${API}/**`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const path = new URL(route.request().url()).pathname;
    const body = path === '/api/me' ? me : path === '/api/access/request' ? request : path === '/api/access' ? access ?? {} : { learners: [] };
    await route.fulfill({ status: 200, headers: { ...CORS, 'content-type': 'application/json' }, body: JSON.stringify(body) });
  });
}

async function signIn(page: Page) {
  await page.goto(`${BASE}/`);
  await goToView(page, /Sign in/);
  await page.getByRole('button', { name: /Sign in/ }).last().click();
}

for (const [device, viewport] of [['phone', { width: 390, height: 844 }], ['desktop', { width: 1280, height: 900 }]] as const) {
  test(`ask ${device}`, async ({ page }) => {
    await page.setViewportSize(viewport);
    await mock(page, { sub: 'auth0|pat', email: 'pat@example.com', roles: [], waiting: { my_expert_request: DEC_20 } }, { state: 'none', requested_at: null });
    await signIn(page);
    await page.waitForTimeout(1500);
    await page.screenshot({ path: `/tmp/jimhillr-screenshots/ask-to-join--${device}--${WHEN}.png`, fullPage: true });
  });
  if (WHEN === 'after') {
    test(`waiting ${device}`, async ({ page }) => {
      await page.setViewportSize(viewport);
      await mock(page, { sub: 'auth0|pat', email: 'pat@example.com', roles: [], waiting: { my_expert_request: DEC_20 } }, { state: 'waiting', asked_at: DEC_20, note: 'Reading specialist for K to 2. I teach letter formation every day.' });
      await signIn(page);
      await expect(page.getByText('Waiting')).toBeVisible();
      await page.screenshot({ path: `/tmp/jimhillr-screenshots/ask-waiting--${device}--after.png`, fullPage: true });
    });
    test(`declined ${device}`, async ({ page }) => {
      await page.setViewportSize(viewport);
      await mock(page, { sub: 'auth0|pat', email: 'pat@example.com', roles: [], waiting: { my_expert_declined: DEC_20 } }, { state: 'declined', declined_at: DEC_20 });
      await signIn(page);
      await expect(page.getByText('Not this time')).toBeVisible();
      await page.screenshot({ path: `/tmp/jimhillr-screenshots/ask-not-this-time--${device}--after.png`, fullPage: true });
    });
    test(`agreement ${device}`, async ({ page }) => {
      await page.setViewportSize(viewport);
      await mock(page, { sub: 'auth0|pat', email: 'pat@example.com', roles: ['expert'], waiting: { expert_agreement: true } }, { state: 'approved', agreed: true });
      await signIn(page);
      await expect(page.getByRole('button', { name: 'I agree' })).toBeVisible();
      await page.screenshot({ path: `/tmp/jimhillr-screenshots/expert-agreement--${device}--after.png`, fullPage: true });
    });
  }
  test(`admin ${device}`, async ({ page }) => {
    await page.setViewportSize(viewport);
    const access = {
      levels: [{ relation: 'domain_expert', name: 'Domain expert', description: 'Reviews the letters and leaves feedback.' }],
      requests: [{ sub: 'auth0|pat', email: 'pat@example.com', requested_at: DEC_20, note: 'Reading specialist for K to 2. I teach letter formation every day.' }],
      people: [], history: [],
    };
    await mock(page, { sub: 'auth0|owner', email: 'jim@example.com', roles: ['admin'], waiting: { expert_requests: 1 } }, {}, access);
    await signIn(page);
    await expect(page.getByText('pat@example.com')).toBeVisible();
    await page.screenshot({ path: `/tmp/jimhillr-screenshots/admin-experts--${device}--${WHEN}.png`, fullPage: true });
  });
}
