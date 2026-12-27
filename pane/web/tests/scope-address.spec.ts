import { test, expect, type Page } from '@playwright/test';

/**
 * The filter in the address (pane decision 0007, PANE-021): a link opens
 * pane already narrowed without touching the choice this browser keeps,
 * and every link in pane carries the choice on.
 */

test.beforeEach(async ({ page }) => {
  await page.route('**/api/github/**', (route) => {
    const url = route.request().url();
    return route.fulfill({
      json: url.includes('/merged') ? { total_count: 0, items: [] } : [],
    });
  });
});

const summary = (page: Page) => page.getByTestId('scope-summary');
const main = (page: Page) => page.getByRole('navigation', { name: 'Main' });
const stored = (page: Page) => page.evaluate(() => localStorage.getItem('pane.scope.v1'));
const press = (page: Page, plane: string) =>
  page.getByTestId('scope-bar').getByRole('button', { name: plane, exact: true }).click();

test('a link opens pane narrowed, and every link in pane keeps it @req:PANE-021', async ({ page }) => {
  await page.goto('/');
  await press(page, 'Dev');
  await expect(summary(page)).toHaveText('Dev plane');
  const kept = await stored(page);

  // The address wins over the stored choice and doesn't overwrite it.
  await page.goto('/projects?plane=product&project=bear_down');
  await expect(summary(page)).toHaveText('bear_down');
  const names = page.getByTestId('projects').locator('a.project-name');
  await expect(names.first()).toHaveText(/^bear_down/);
  expect(await stored(page)).toBe(kept);

  // Every link to a page of pane carries it, so a copied one works too.
  // Those starting with # stay on this page.
  const links = await page.locator('a[href^="/"]').evaluateAll((all) => all.map((a) => a.getAttribute('href')!));
  expect(links.length).toBeGreaterThan(10);
  for (const link of links) {
    expect(link).toMatch(/[?&]plane=product&project=bear_down$/);
  }

  // Following one keeps it, marks the page open in the nav, and so do the
  // map's boxes, which aren't links.
  await main(page).getByRole('link', { name: 'Backlog', exact: true }).click();
  await expect(page).toHaveURL('/backlog?plane=product&project=bear_down');
  await expect(main(page).locator('[aria-current="page"]')).toHaveText('Backlog');
  await main(page).getByRole('link', { name: 'System', exact: true }).click();
  await page.getByTestId('system-map').locator('.map-box').first().click();
  await expect(page).toHaveURL(/\/system\?at=[^&]+&.*plane=product&project=bear_down$/);
  await expect(summary(page)).toHaveText('bear_down');
  expect(await stored(page)).toBe(kept);

  // An address without the fields still opens on the stored choice, and
  // then shows it, ready to send.
  await page.goto('/work');
  await expect(summary(page)).toHaveText('Dev plane');
  await expect(page).toHaveURL('/work?plane=dev');
});

test('the address follows the filter bar, also after Back @req:PANE-021', async ({ page }) => {
  await page.goto('/backlog');
  await expect(summary(page)).toHaveText('All projects');
  await expect(page).toHaveURL('/backlog');
  await main(page).getByRole('link', { name: 'Money', exact: true }).click();
  await expect(page).toHaveURL('/money');

  // A press changes the address in place: no scroll, no step for Back.
  // (Little enough that the bar stays in view, so the press scrolls nothing.)
  await page.evaluate(() => window.scrollTo(0, 10));
  await press(page, 'Shared');
  await expect(page).toHaveURL('/money?plane=shared');
  expect(await page.evaluate(() => window.scrollY)).toBe(10);

  // Back goes to the page before, still as the bar says.
  await page.goBack();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Backlog');
  await expect(summary(page)).toHaveText('Shared plane');
  await expect(page).toHaveURL('/backlog?plane=shared');
  await expect(main(page).locator('[aria-current="page"]')).toHaveText('Backlog');

  await page.getByTestId('scope-clear').click();
  await expect(page).toHaveURL('/backlog');
  await page.reload();
  await expect(summary(page)).toHaveText('All projects');
});
