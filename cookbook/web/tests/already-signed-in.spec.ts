import { expect, type Page } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';
import { pretendAuth0 } from './pretend-auth0';

/**
 * One sign-in for every jimhillr app (auth_sdk decision 0011): after one
 * press of Sign in here, Cookbook opens signed in whenever the person is signed
 * in to their account, from any app. A browser nobody signed in with never
 * reaches the sign-in page.
 */

const NAME = 'Pat Tester';
const KEY = 'auth_signed_in_here';
const header = (page: Page) => page.locator('#header');
const signIn = (page: Page) => header(page).getByRole('button', { name: 'Sign in with jimhillr' });
const account = (page: Page) => header(page).getByLabel(`Account: ${NAME}`);
const remembered = (page: Page) => page.evaluate((key) => localStorage.getItem(key), KEY);

test.skip(!!process.env.BASE_URL, 'the pretend Auth0 is for the debug build');

test('after one sign-in here, the app opens signed in and stays on its page @req:COOK-004', async ({ page }) => {
  const tenant = await pretendAuth0(page, 'test|pat', NAME);
  await page.goto('/recipe/1');
  await pageReady(page);
  await signIn(page).click();
  await expect(account(page)).toBeVisible();
  expect(tenant.silentAsks).toBe(0);

  await page.goto('/recipe/1');
  await expect(account(page)).toBeVisible();
  await expect(page).toHaveURL(/\/recipe\/1$/);
  expect(tenant.silentAsks).toBe(1);
  // The frame is gone once it has answered.
  await expect(page.locator('iframe')).toHaveCount(0);
  // The note says that somebody signed in, not who.
  expect(await remembered(page)).toBe('1');
});

test('someone signed in from another app is signed in here too', async ({ page }) => {
  const tenant = await pretendAuth0(page, 'test|pat', NAME);
  await page.addInitScript((key) => localStorage.setItem(key, '1'), KEY);
  // Signed out of their account everywhere: the button, and no error.
  await page.goto('/recipe/1');
  await expect.poll(() => tenant.silentAsks).toBe(1);
  await expect(page.locator('iframe')).toHaveCount(0);
  await expect(signIn(page)).toBeVisible();
  await expect(header(page).locator('.ds-account')).not.toHaveAttribute('data-state', 'error');

  // They sign in to another app, then come back here.
  tenant.signedIn = true;
  await page.goto('/recipe/1');
  await expect(account(page)).toBeVisible();
});

test('after Sign out here, the app asks nothing until Sign in is pressed', async ({ page }) => {
  const tenant = await pretendAuth0(page, 'test|pat', NAME);
  await page.goto('/recipe/1');
  await pageReady(page);
  await signIn(page).click();
  await account(page).click();
  await header(page).getByRole('button', { name: 'Sign out' }).click();
  await page.waitForURL('https://account.jimhillr.com/**');

  // Even if the account is signed in again from another app.
  tenant.signedIn = true;
  await page.goto('/recipe/1');
  await pageReady(page);
  await expect(signIn(page)).toBeVisible();
  expect(await remembered(page)).toBeNull();
  expect(tenant.silentAsks).toBe(0);
});

test('a silent answer signed by a stranger signs nobody in, and shows no error', async ({ page }) => {
  const tenant = await pretendAuth0(page, 'test|impostor', NAME);
  Object.assign(tenant, { signedIn: true, forged: true });
  await page.addInitScript((key) => localStorage.setItem(key, '1'), KEY);
  const token = page.waitForResponse('https://account.jimhillr.com/oauth/token');
  await page.goto('/recipe/1');
  await token;
  await expect(page.locator('iframe')).toHaveCount(0);
  await expect(signIn(page)).toBeVisible();
  await expect(account(page)).toHaveCount(0);
});
