import { test, expect } from '@playwright/test';
import { pageReady } from './nav';

/**
 * Each weekly plan lists the staples the week assumes are in the kitchen
 * (COOK-008), once, above the shopping list, with the amounts its recipes
 * use. A theme still marked "(placeholder)" is left off until a curator
 * sets a real one.
 *
 * Week 48 has seven recipes that each use 2 tablespoons olive oil, 2 cloves
 * garlic and salt and pepper.
 */
test.describe('Plan theme and kitchen staples', { tag: '@req:COOK-008' }, () => {
  test('lists the kitchen staples once, above the shopping list', async ({ page }) => {
    await page.goto('/plan/48');
    await pageReady(page);

    const staplesSection = page.locator('.plan-staples');
    const shoppingList = page.locator('.plan-shopping-list');

    await expect(staplesSection.getByRole('heading', { name: 'Kitchen Staples' })).toBeVisible();
    await expect(staplesSection.locator('.staple-item')).toHaveText([
      '14 cloves garlic',
      '14 tablespoons olive oil',
      'Salt and pepper',
    ]);
    // The shopping list doesn't repeat them.
    await expect(shoppingList.getByRole('heading', { name: 'Staples' })).toHaveCount(0);
    await expect(shoppingList.locator('.shopping-item', { hasText: /olive oil|garlic|salt/i }))
      .toHaveCount(0);

    const staplesBox = await staplesSection.boundingBox();
    const shoppingBox = await shoppingList.boundingBox();
    expect(staplesBox).not.toBeNull();
    expect(shoppingBox).not.toBeNull();
    expect(staplesBox!.y).toBeLessThan(shoppingBox!.y);
  });

  test('leaves a placeholder theme off the page', async ({ page }) => {
    await page.goto('/plan/1');
    await pageReady(page);

    await expect(page.locator('.plan-staples')).toBeVisible();
    await expect(page.locator('.plan-theme')).toHaveCount(0);
    await expect(page.locator('#content')).not.toContainText('placeholder');
  });
});
