import { test, expect, type Page } from '@playwright/test';

/**
 * The filter bar above every page and the left bar by domain (pane decision
 * 0007, PANE-021): pick planes and projects once, and every page lists,
 * counts and sums only those; nothing picked is everything, the roll-up.
 * The tests check structure, not particular numbers, so they pass against
 * any snapshot of the repo.
 */

test.beforeEach(async ({ page }) => {
  // Today and Approve read GitHub and pane's Worker; answer with empty
  // lists so these tests never depend on either.
  await page.route('**/api/github/**', (route) => {
    const url = route.request().url();
    return route.fulfill({
      json: url.includes('/merged') ? { total_count: 0, items: [] } : [],
    });
  });
});

const summary = (page: Page) => page.getByTestId('scope-summary');
const rollupRows = (page: Page) => page.getByTestId('today-rollup').getByTestId('rollup-row');

async function pick(page: Page, project: string) {
  const picker = page.getByTestId('scope-projects');
  await picker.locator('summary').click();
  await picker.getByLabel(project, { exact: true }).check();
  await picker.locator('summary').click();
}

test('Today rolls up every project, and a plane narrows it everywhere @smoke @req:PANE-021', async ({ page }) => {
  await page.goto('/');
  await expect(summary(page)).toHaveText('All projects');
  await expect(rollupRows(page).first()).toBeVisible();
  const all = await rollupRows(page).count();
  const planes = await rollupRows(page).locator('td:nth-of-type(1)').allTextContents();
  expect(new Set(planes).size).toBeGreaterThan(1);

  await page.getByTestId('scope-bar').getByRole('button', { name: 'Product', exact: true }).click();
  await expect(summary(page)).toHaveText('Product plane');
  const product = await rollupRows(page).count();
  expect(product).toBeGreaterThan(0);
  expect(product).toBeLessThan(all);
  for (const plane of await rollupRows(page).locator('td:nth-of-type(1)').allTextContents()) {
    expect(plane).toBe('Product');
  }
  // What belongs to no project is in the dev plane, and says where it went.
  await expect(page.getByTestId('today-repo-wide-hidden')).toBeVisible();

  // The choice stays on the next page, and after a reload.
  await page.getByRole('navigation', { name: 'Main' }).getByRole('link', { name: 'Backlog', exact: true }).click();
  await expect(summary(page)).toHaveText('Product plane');
  await expect(page.getByTestId('other-work').getByRole('heading', { level: 2 })).toHaveText(/Other work\s*0$/);
  await page.reload();
  await expect(summary(page)).toHaveText('Product plane');

  await page.getByTestId('scope-clear').click();
  await expect(summary(page)).toHaveText('All projects');
  await expect(page.getByTestId('scope-clear')).toHaveCount(0);
});

test('picking projects narrows lists, but never hides a page opened by its address @req:PANE-021', async ({ page }) => {
  await page.goto('/projects');
  const names = page.getByTestId('projects').locator('a.project-name');
  await expect(names.first()).toBeVisible();
  const all = await names.count();

  await pick(page, 'pane');
  await expect(summary(page)).toHaveText('pane');
  expect(await names.count()).toBeLessThan(all);
  for (const name of await names.allTextContents()) {
    expect(name).toMatch(/^pane(\/|$)/);
  }

  await pick(page, 'chores');
  await expect(summary(page)).toHaveText('2 projects');

  // The work list counts only the projects shown.
  await page.goto('/work');
  await expect(page.getByTestId('work-count')).toHaveText(/^Showing (\d+) of \1$/);
  const files = await page.getByTestId('work-items').locator('.meta a').allTextContents();
  expect(files.length).toBeGreaterThan(0);
  for (const file of files) {
    expect(file).toMatch(/^(pane|chores)\//);
  }

  // A project outside the choice still opens by its address.
  await page.goto('/projects/standards');
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('standards');
  await expect(page.getByText('No project at this path')).toHaveCount(0);
});

test('human issues narrow to the projects chosen @req:PANE-021', async ({ page }) => {
  await page.goto('/human-issues');
  // Each row's first detail is its project.
  const projects = page.getByTestId('human-issues').locator('.meta > span:first-child');
  await expect(projects.first()).toBeAttached();
  const all = await projects.allTextContents();
  const chosen = all.find((project) => project !== 'Repo-wide');
  test.skip(chosen === undefined, 'no open human task names a project');

  await pick(page, chosen!);
  await expect(projects).toHaveText(all.filter((project) => project === chosen));
  await expect(page.getByTestId('human-repo-wide-hidden')).toBeVisible();
  await expect(page.getByTestId('privacy-requests')).toHaveCount(0);

  await page.getByTestId('scope-clear').click();
  await expect(projects).toHaveCount(all.length);
  await expect(page.getByTestId('privacy-requests')).toBeVisible();
});

test('Scale prices the part of each level the projects chosen make up @req:PANE-021 @req:PANE-016', async ({ page }) => {
  await page.goto('/scale');
  const products = page.getByTestId('scale-products');
  const levels = page.getByTestId('scale-levels');
  // The row's estimates and the total's, one per level.
  const row = products.locator('tbody tr').filter({ has: page.getByRole('link', { name: 'sparkhill', exact: true }) });
  await expect(row).toBeVisible();
  const estimates = (await row.locator('td').allTextContents()).slice(2);
  const suite = await levels.locator('tbody td:nth-of-type(1)').allTextContents();
  expect((await products.locator('tfoot td').allTextContents()).slice(2)).toEqual(suite);
  await expect(page.getByTestId('scale-part-note')).toHaveCount(0);

  await pick(page, 'sparkhill');
  await expect(products.locator('tbody tr')).toHaveCount(1);
  await expect(page.getByTestId('scale-part-note')).toContainText('shared with the rest');
  await expect(page.getByTestId('scope-note')).toHaveCount(0);
  // Its estimates don't change; the total is now its own, beside the suite's.
  expect((await row.locator('td').allTextContents()).slice(2)).toEqual(estimates);
  expect((await products.locator('tfoot td').allTextContents()).slice(2)).toEqual(estimates);
  await expect(levels.locator('tbody td:nth-of-type(1)')).toHaveText(estimates);
  await expect(levels.locator('tbody td:nth-of-type(2)')).toHaveText(suite);

  // A project that isn't in the estimates says so instead of showing $0.
  await page.getByTestId('scope-clear').click();
  await pick(page, 'pane');
  await expect(page.getByTestId('scale-none-shown')).toBeVisible();
  await expect(products).toHaveCount(0);
});

test('a page the filter cannot narrow yet says so @req:PANE-021', async ({ page }) => {
  await page.goto('/money');
  await expect(page.getByTestId('free-tiers')).toBeVisible();
  await expect(page.getByTestId('scope-note')).toHaveCount(0);

  await page.getByTestId('scope-bar').getByRole('button', { name: 'Shared', exact: true }).click();
  await expect(page.getByTestId('scope-note')).toContainText("can't be narrowed to the projects shown yet");
});

test('the left bar groups pages by domain @req:PANE-021', async ({ page }) => {
  await page.goto('/');
  const nav = page.getByRole('navigation', { name: 'Main' });
  await expect(nav.getByRole('heading', { level: 2 })).toHaveText([
    'Work',
    'Review',
    'Health',
    'Cost',
    'Infrastructure',
    'Design',
    'Projects',
  ]);

  // The Design domain: the map, and every plan and decision.
  await nav.getByRole('link', { name: 'Plans and decisions', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Plans and decisions');
  await expect(page.getByTestId('plans-decisions').getByRole('link').first()).toBeVisible();
});

test('the filter bar works at phone width @req:PANE-021 @req:PANE-006', async ({ page }) => {
  await page.setViewportSize({ width: 375, height: 800 });
  await page.goto('/backlog');
  // The domains fold behind Menu, so the page starts near the top, and
  // every page is two taps away.
  const nav = page.getByRole('navigation', { name: 'Main' });
  await expect(nav.getByRole('link', { name: 'Money', exact: true })).toBeHidden();
  await nav.getByRole('button', { name: 'Menu' }).click();
  await nav.getByRole('link', { name: 'Money', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Money');
  await expect(nav.getByRole('link', { name: 'Backlog', exact: true })).toBeHidden();

  // The picker is a sheet whose Done stays in reach however far its list
  // is scrolled, and every control is a full fingertip tall.
  const picker = page.getByTestId('scope-projects');
  const opener = picker.locator('summary');
  const done = page.getByTestId('scope-done');
  await opener.click();
  await picker.getByLabel('pane', { exact: true }).check();
  await picker.getByRole('checkbox').last().scrollIntoViewIfNeeded();
  await expect(done).toBeInViewport({ ratio: 1 });
  for (const control of [opener, done, picker.locator('label').first()]) {
    expect((await control.boundingBox())!.height).toBeGreaterThanOrEqual(44);
  }
  await done.click();
  await expect(done).toBeHidden();
  await expect(opener).toBeFocused();
  await expect(summary(page)).toHaveText('pane');

  // A tap beside the sheet closes it too, and so does Escape.
  await opener.click();
  await page.getByTestId('scope-backdrop').click({ position: { x: 20, y: 20 } });
  await expect(done).toBeHidden();
  await opener.click();
  await page.keyboard.press('Escape');
  await expect(done).toBeHidden();

  // Nothing spills past the screen's edge.
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
  expect(overflow).toBeLessThanOrEqual(0);
});
