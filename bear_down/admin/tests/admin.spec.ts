import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Page } from '@playwright/test';
import { pretendAuth0 } from '../../../cookbook/web/tests/pretend-auth0';
import { asDeployed, pretendWorker } from './deployed';

const SIGN_IN = 'Sign in with jimhillr';
const PROBLEM = {
  key: 'scores-asleep',
  what: "The live scores haven't been read for over 13 hours, so the next game may have none.",
  fix: 'Check that BALLDONTLIE is up.',
};

/**
 * What axe finds, except in the shared page's Make admin button, whose name
 * doesn't hold its own words (../../issues/make-admin-button-name.md).
 */
async function axe(page: Page) {
  return (await new AxeBuilder({ page }).exclude('.access-make-admin').analyze()).violations;
}

test('an admin signs in and sees what is wrong, who has access, the flags and the visitors', async ({ page }, info) => {
  const blocked = await asDeployed(page);
  const tenant = await pretendAuth0(page, 'auth0|sam', 'Sam');
  const worker = await pretendWorker(page, { admin: true, problems: [PROBLEM] });

  await page.goto('/admin');
  const button = page.getByRole('button', { name: SIGN_IN });
  await expect(button).toBeVisible();
  // It never signs anyone in by itself (standards decision 0051).
  expect(tenant.audiences).toEqual([]);
  expect(await axe(page)).toEqual([]);
  await page.screenshot({ path: info.outputPath('signed-out.png'), fullPage: true });

  await button.click();
  await expect(page.getByRole('heading', { name: 'People and access' })).toBeVisible();
  expect(tenant.audiences).toEqual(['https://api.bear-down.jimhillr.com/admin']);
  await expect(page).toHaveURL('/admin');
  await expect(page.getByText(PROBLEM.what)).toBeVisible();
  await expect(page.getByText(PROBLEM.fix)).toBeVisible();
  await expect(page.getByText('ana@example.com', { exact: true })).toBeVisible();
  expect(await axe(page)).toEqual([]);
  await page.screenshot({ path: info.outputPath('people.png'), fullPage: true });

  await page.getByRole('button', { name: 'Flags' }).click();
  await expect(page.getByRole('heading', { name: 'Flags', exact: true })).toBeVisible();
  await expect(page.getByText('Runway bar', { exact: false }).first()).toBeVisible();
  expect(await axe(page)).toEqual([]);
  await page.screenshot({ path: info.outputPath('flags.png'), fullPage: true });

  await page.getByRole('button', { name: 'Visitors' }).click();
  await expect(page.getByRole('heading', { name: 'Visitors', exact: true })).toBeVisible();
  await expect(page.getByText('Visits today so far')).toBeVisible();
  await expect(page.getByText(' visitors, ')).toBeVisible();
  const day = await page.getByText(' visitors, ').textContent();
  await page.locator('.admin-hit').nth(3).click();
  await expect(page.getByText(' visitors, ')).not.toHaveText(day ?? '');
  await page.getByText('Every day in a table').click();
  await expect(page.getByRole('row')).toHaveCount(31);
  await page.getByText('Every day in a table').click();
  expect(await axe(page)).toEqual([]);
  await page.evaluate(() => scrollTo(0, 0));
  await page.screenshot({ path: info.outputPath('visitors.png'), fullPage: true });

  // The token is in memory only, so nothing on the device holds it.
  expect(worker.tokens).toEqual(new Set([`Bearer ${tenant.accessToken}`]));
  const kept = await page.evaluate(() => JSON.stringify([{ ...localStorage }, { ...sessionStorage }, document.cookie]));
  expect(kept).not.toContain(tenant.accessToken);
  expect(blocked).toEqual([]);
  await page.reload();
  await expect(button).toBeVisible();
});

test('someone else gets no admin page, and the owner can become an admin', async ({ page }, info) => {
  await asDeployed(page);
  await pretendAuth0(page, 'auth0|sam', 'Sam');
  const worker = await pretendWorker(page, { owner: true });
  await page.goto('/admin');
  await page.getByRole('button', { name: SIGN_IN }).click();
  await expect(page.getByRole('heading', { name: "You don't have access to this page" })).toBeVisible();
  await expect(page.getByText('sam@example.com')).toBeVisible();
  await expect(page.getByText('People and access')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Request access' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Become an admin' }).click();
  await expect(page.getByText("You're an admin of Bear Down now")).toBeVisible();
  expect(worker.becameAdmin).toBe(true);
  expect(await axe(page)).toEqual([]);
  await page.screenshot({ path: info.outputPath('no-access.png'), fullPage: true });
});

test('a sign-in that stopped says so and can be started again', async ({ page }) => {
  await asDeployed(page);
  await pretendAuth0(page, 'auth0|sam', 'Sam');
  await pretendWorker(page, { admin: true });
  await page.goto('/admin?error=access_denied&error_description=User+cancelled&state=x');
  await expect(page.getByRole('heading', { name: 'You left before signing in' })).toBeVisible();
  await expect(page).toHaveURL('/admin');
  await page.locator('main').getByRole('button').first().click();
  await expect(page.getByText('Nothing is wrong right now.')).toBeVisible();
});
