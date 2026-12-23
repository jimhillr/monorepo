import { expect, test } from './csp';

/**
 * Help shows Spark Hill's user guide inside Blue Eel (the user feedback
 * plan's in-app user guides, src/pages/help.rs): Getting help first, a
 * search over the headings, a deep link to each section, and nothing
 * fetched to show it, so it works with the network off (FDBK-005,
 * FDBK-009).
 */

test('Help in the menu shows the guide with Getting help first @req:FDBK-009', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await page.locator('aside.rail').getByRole('link', { name: /^Help/ }).click();
  await expect(page).toHaveURL(/\/help$/);
  await expect(page.getByRole('heading', { level: 1, name: 'Help' })).toBeVisible();
  const headings = page.locator('.help-section').locator('h2, h3, h4');
  await expect(headings.first()).toHaveText('Getting help');
  await expect(page.getByRole('heading', { level: 2, name: 'Using Blue Eel', exact: true })).toBeVisible();
});

test('a deep link opens its section, and links within the guide stay in help @req:FDBK-009', async ({ page }) => {
  await page.goto('/help#blue-eel-how-to-set-up-a-learner');
  const section = page.locator('#blue-eel-how-to-set-up-a-learner');
  await expect(section).toHaveText('How to set up a learner');
  await expect(section).toBeInViewport();
  // A link to another guide page's heading moves within help.
  await page.goto('/help');
  await page.locator('.help-body a[href="#blue-eel-getting-started"]').first().click();
  await expect(page).toHaveURL(/\/help#blue-eel-getting-started$/);
  await expect(page.locator('#blue-eel-getting-started')).toBeInViewport();
  await expect(page.getByRole('heading', { level: 1, name: 'Help' })).toBeAttached();
});

test('searching lists the headings with those words', async ({ page }) => {
  await page.goto('/help');
  const search = page.getByRole('searchbox', { name: 'Search the help' });
  await search.fill('guardian session');
  await expect(page.getByRole('status')).toHaveText('1 heading matches.');
  const contents = page.getByRole('navigation', { name: 'Help contents' });
  await expect(contents.getByRole('link')).toHaveText(['How a guardian starts a learner session']);
  await search.fill('zebra crossing');
  await expect(page.getByRole('status')).toHaveText('No heading has those words.');
});

test('the ? beside Practice settings opens its section of the guide @req:FDBK-009', async ({ page }) => {
  await page.goto('/settings');
  await page.getByRole('link', { name: 'Help: Setting up a learner' }).click();
  await expect(page).toHaveURL(/\/help#blue-eel-how-to-set-up-a-learner$/);
  await expect(page.locator('#blue-eel-how-to-set-up-a-learner')).toBeInViewport();
});

test('help works with the network off @req:FDBK-005', async ({ page, context }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await expect(page.locator('main#content')).toBeVisible();
  await context.setOffline(true);
  await page.locator('a.menu-help').first().click();
  await expect(page.getByRole('heading', { level: 1, name: 'Help' })).toBeVisible();
  await expect(page.getByRole('heading', { name: 'Getting help' }).first()).toBeVisible();
  await context.setOffline(false);
});
