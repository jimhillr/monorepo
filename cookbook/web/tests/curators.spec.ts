import { expect, type Page } from '@playwright/test';
import { test } from './app';
import AxeBuilder from '@axe-core/playwright';
import { pageReady } from './nav';
import { pretendAuth0 } from './pretend-auth0';

/**
 * The curators' pages at /curators (src/curators.rs): on in the debug build
 * these tests use, off on the live site until one-app-3-turn-curator-pages-on
 * (cookbook/issues). Auth0 and the curators' server are both pretend; the
 * server's own rules are tested in manage_worker/tests/e2e.rs.
 */

const live = !!process.env.BASE_URL;
const SERVER = 'https://cookbook-manage.jimhillr.com/api/me';
const AUDIENCE = 'https://jimhillr-cookbook-manage.pages.dev/api';
const SUB = 'auth0|made-up';

/** Makes the curators' server answer `status`; returns the tokens it saw. */
async function pretendServer(page: Page, status: number, body: object) {
  const tokens: (string | undefined)[] = [];
  await page.route(SERVER, async (route) => {
    tokens.push(route.request().headers()['authorization']);
    await route.fulfill({ status, json: body, headers: { 'access-control-allow-origin': '*' } });
  });
  return tokens;
}

async function signInFromCurators(page: Page) {
  await page.goto('/curators');
  await pageReady(page);
  await page.locator('#content').getByRole('button', { name: 'Sign in with jimhillr' }).click();
  await expect(page).toHaveURL(/\/curators$/);
}

test('the live site has no curators page yet', { tag: ['@smoke', '@req:COOK-011'] }, async ({ page }) => {
  test.skip(!live, 'the debug build has the page on');
  await page.goto('/curators');
  await expect(page.getByRole('heading', { name: 'Page not found' })).toBeVisible();
});

test.describe('Curators pages', { tag: ['@req:COOK-011', '@req:COOK-012'] }, () => {
  test.skip(live, 'the live site has the page off');

  test('a curator signs in and sees how far the book has come', async ({ page }) => {
    const tenant = await pretendAuth0(page, SUB, 'Pat Curator');
    const tokens = await pretendServer(page, 200, { sub: SUB });
    await signInFromCurators(page);

    await expect(page.getByRole('heading', { name: 'Toward the book' })).toBeVisible();
    await expect(page.locator('.manage-progress-summary')).toContainText('of 365 recipes');
    expect(tenant.audiences).toEqual([AUDIENCE]);
    expect(new Set(tokens)).toEqual(new Set([`Bearer ${tenant.accessToken}`]));

    // The token is never stored where another person on the device finds it.
    const stored = await page.evaluate(() =>
      JSON.stringify([{ ...localStorage }, { ...sessionStorage }, document.cookie]),
    );
    expect(stored).not.toContain(tenant.accessToken);

    await pageReady(page);
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, 'no sideways scrolling').toBeLessThanOrEqual(0);
    const results = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(results.violations).toEqual([]);
  });

  test('someone else signed in sees no curator page', async ({ page }) => {
    await pretendAuth0(page, SUB, 'Sam Reader');
    await pretendServer(page, 403, { error: 'only the cookbook curators may use this app' });
    await signInFromCurators(page);

    await expect(
      page.getByRole('heading', { name: 'Only the curators can open this page' }),
    ).toBeVisible();
    await expect(page.locator('#content')).toContainText(SUB);
    await expect(page.getByText('Toward the book')).toHaveCount(0);
  });

  test('a plain header sign-in is asked to sign in again for this page', async ({ page }) => {
    const tenant = await pretendAuth0(page, SUB, 'Pat Curator');
    await pretendServer(page, 401, { error: 'sign in first' });
    await page.goto('/curators');
    await pageReady(page);
    await page.locator('#header').getByRole('button', { name: 'Sign in with jimhillr' }).click();
    // Signed-out visitors see the same heading, so wait for the name first.
    await expect(page.locator('#header')).toContainText('Pat Curator');
    await expect(page).toHaveURL(/\/curators$/);

    await expect(page.getByRole('heading', { name: 'For the curators' })).toBeVisible();
    expect(tenant.audiences).toEqual([null]);
  });

  test('signed out, nothing is asked of the server', async ({ page }) => {
    await pretendAuth0(page, SUB, 'Pat Curator');
    const tokens = await pretendServer(page, 200, { sub: SUB });
    await page.goto('/curators');
    await pageReady(page);

    await expect(page.getByRole('heading', { name: 'For the curators' })).toBeVisible();
    expect(tokens).toEqual([]);
  });
});
