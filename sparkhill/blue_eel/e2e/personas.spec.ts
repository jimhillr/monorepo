import { expect, test, type Page } from './csp';
import { mockExpert } from './expert';
import { goToView, openLeftBar } from './settings-panel';

/**
 * Personas (auth_sdk decision 0007, src/pages/personas.rs and
 * src/components/persona_bar.rs): the admin and testers see Blue Eel as a
 * guardian, a learner, a domain expert or an educator, on sample rows
 * only. The Worker's side, sample rows and refusals, is tested in
 * blue_eel_manage_worker/src/persona/tests.rs and tests/e2e/personas.rs, and
 * guardian-worker.spec.ts runs both together; here the Worker is mocked.
 */

const API = 'https://api.blue-eel.jimhillr.com/api';
const ORIGIN = new URL(process.env.BASE_URL ?? 'http://localhost:8080').origin;
const CORS = {
  'access-control-allow-origin': ORIGIN,
  'access-control-allow-headers': 'authorization, content-type',
  'access-control-allow-methods': 'GET, POST',
};

const PERSONAS = [
  ['guardian', 'Guardian', 'A parent or legal guardian of the sample family: My learners, Start a session and Data.'],
  ['learner', 'Learner', 'Sample Ava in a timed learner session, with the guardian\'s pages off.'],
  ['domain_expert', 'Domain expert', 'An appointed domain expert, with a few sample notes and labeled tracings.'],
  ['educator', 'Educator', 'A teacher on My class, with a sample school and class and no programs yet, who can make and change sample programs.'],
].map(([key, name, description]) => ({ key, name, description, level: null, sample: 'sample_family', flags: [] }));

/** The admin, with the Worker answering `/api/me` and `/api/personas` as for `persona` (none when null). */
async function mockAdmin(page: Page, persona: string | null): Promise<void> {
  await mockExpert(page, { admin: true });
  const active = PERSONAS.find((p) => p.key === persona);
  const expires_at = Math.floor(Date.now() / 1000) + 8 * 3600;
  await page.route(`${API}/**`, async (route) => {
    if (route.request().method() === 'OPTIONS') return route.fulfill({ status: 204, headers: CORS });
    const path = new URL(route.request().url()).pathname;
    if (path !== '/api/me' && path !== '/api/personas') return route.fallback();
    const body =
      path === '/api/me'
        ? {
            sub: active ? 'sample|0123456789abcdef' : 'auth0|owner',
            email: 'ana@example.com',
            roles: active ? ['guardian'] : ['admin'],
            waiting: {},
            personas: true,
            persona: active ? { key: active.key, name: active.name, expires_at } : null,
          }
        : { personas: PERSONAS, active: active ? { key: active.key, name: active.name, expires_at } : null };
    await route.fulfill({ status: 200, headers: { ...CORS, 'content-type': 'application/json' }, body: JSON.stringify(body) });
  });
}

async function signIn(page: Page): Promise<void> {
  await goToView(page, /Sign in/);
  await page.getByRole('main').getByRole('button', { name: 'Sign in', exact: true }).click();
  await expect(page.locator('.actor-chip')).toBeVisible();
}

test('the admin finds Personas under Testing and every persona on its page @req:SPRK-038 @eval:persona-banner-and-stop', async ({ page }) => {
  await page.goto('/');
  await mockAdmin(page, null);
  await signIn(page);
  await expect(page.locator('.actor-role')).toHaveText('Admin');
  await goToView(page, /^Personas/);
  await expect(page).toHaveURL(/\/personas$/);
  await expect(page.getByRole('heading', { level: 1, name: 'Personas' })).toBeVisible();
  for (const persona of PERSONAS) {
    await expect(page.getByText(persona.description)).toBeVisible();
  }
  // The sample data they share is said once, and each has a real button.
  await expect(page.getByText('On sample data:')).toHaveCount(1);
  const button = page.getByRole('button', { name: 'See the app as Guardian' });
  await expect.poll(() => button.evaluate((b) => getComputedStyle(b).borderTopWidth)).not.toBe('0px');
  await expect.poll(() => button.evaluate((b) => getComputedStyle(b).backgroundColor)).not.toBe('rgba(0, 0, 0, 0)');
  expect((await button.boundingBox())!.height).toBeGreaterThanOrEqual(44);
  // No banner while no persona is on.
  await expect(page.getByRole('status', { name: 'Viewing as a persona' })).toHaveCount(0);
});

test('a persona on shows the banner on every page, with Stop @req:SPRK-038 @eval:persona-banner-and-stop', async ({ page }) => {
  await page.goto('/');
  await mockAdmin(page, 'guardian');
  await signIn(page);
  const banner = page.getByRole('status', { name: 'Viewing as a persona' });
  await expect(banner).toContainText("You're seeing this app as Guardian");
  await expect(banner.getByRole('button', { name: 'Stop' })).toBeVisible();
  await goToView(page, /^Personas/);
  await expect(page).toHaveURL(/\/personas$/);
  await expect(banner).toBeVisible();
});

test('nobody else gets Personas in the left bar @req:SPRK-038 @eval:persona-banner-and-stop', async ({ page }) => {
  await page.goto('/');
  await mockExpert(page, { admin: true });
  await signIn(page);
  await openLeftBar(page);
  await expect(page.getByRole('navigation', { name: 'Views' }).getByRole('link', { name: /^Personas/ })).toHaveCount(0);
});
