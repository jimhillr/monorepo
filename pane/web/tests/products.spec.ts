import { test, expect, type Page } from '@playwright/test';

/**
 * Today's Products strip (standards decision 0055 item 8): a row per product
 * with something waiting for its admin, and a link to that product's Inbox.
 * /api/v1/products is served with fixed rows.
 */

const blueEel = {
  name: 'Blue Eel',
  admin_url: 'https://blue-eel.jimhillr.com/admin',
  needs: ['2 privacy requests', '1 support request'],
  oldest_due: '2027-01-05',
  late: false,
  answered: true,
};

async function strip(page: Page, rows: object[]) {
  await page.route('**/api/v1/products', (route) => route.fulfill({ json: rows }));
  await page.goto('/');
  return page.getByTestId('today-products');
}

test('Today says which product needs its admin, and opens it @req:PANE-020', async ({ page }) => {
  const products = await strip(page, [
    blueEel,
    { ...blueEel, name: 'Cookbook', needs: [], oldest_due: undefined },
  ]);
  const rows = products.getByRole('listitem');
  await expect(rows).toHaveCount(1);
  await expect(rows).toContainText('2 privacy requests, 1 support request');
  await expect(rows).toContainText('Oldest due 2027-01-05');
  await expect(products.locator('.health-red')).toHaveCount(0);
  await expect(products.getByRole('link', { name: 'Open Blue Eel admin' })).toHaveAttribute('href', blueEel.admin_url);
});

test('a late product is red, and one that could not be asked says so @req:PANE-020', async ({ page }) => {
  const products = await strip(page, [
    { ...blueEel, late: true },
    { ...blueEel, name: 'Cookbook', needs: [], oldest_due: undefined, answered: false },
  ]);
  await expect(products.locator('.health-red')).toHaveText('Late, due 2027-01-05');
  await expect(products.getByRole('listitem').nth(1)).toContainText("Couldn't ask it what waits");
});

test('nothing waiting is said once @req:PANE-020', async ({ page }) => {
  const products = await strip(page, [{ ...blueEel, needs: [], oldest_due: undefined }]);
  await expect(products).toContainText('No product needs you.');
  await expect(products.getByRole('listitem')).toHaveCount(0);
});
