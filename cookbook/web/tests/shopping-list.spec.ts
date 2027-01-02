import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';

/**
 * The plan page's shopping list adds up (COOK-003): each ingredient appears
 * once with its quantities summed, the items are grouped by aisle in the
 * order of a walk through the shop, and staples are left to the plan's
 * Kitchen Staples list.
 *
 * Week 50 has seven real recipes that share olive oil, garlic and spices.
 * (Placeholder recipes are left out of the list, so the week must be real.)
 */
test.describe('Shopping list', { tag: '@req:COOK-003' }, () => {
  test('sums repeated ingredients and leaves staples to Kitchen Staples', async ({ page }) => {
    await page.goto('/plan/50');
    await pageReady(page);

    const toBuy = page.locator('.plan-shopping-list .shopping-item');
    const staples = page.locator('.plan-staples .staple-item');

    await expect(staples.filter({ hasText: '14 tablespoons olive oil' })).toHaveCount(1);
    await expect(toBuy.filter({ hasText: '1 1/2 teaspoons ground cumin' })).toHaveCount(1);
    await expect(toBuy.filter({ hasText: 'olive oil' })).toHaveCount(0);
  });

  test('groups the items by aisle, in shop order', async ({ page }) => {
    await page.goto('/plan/50');
    await pageReady(page);

    const aisles = page.locator('.plan-shopping-list .shopping-aisle');
    await expect(aisles.locator('h3')).toHaveText([
      'Produce',
      'Meat and seafood',
      'Dairy and eggs',
      'Bread and bakery',
      'Pantry',
      'Spices',
    ]);
    const produce = aisles.filter({ has: page.locator('h3', { hasText: 'Produce' }) });
    await expect(produce.locator('.shopping-item', { hasText: '4 yellow onions' })).toHaveCount(1);
    const spices = aisles.filter({ has: page.locator('h3', { hasText: 'Spices' }) });
    await expect(spices.locator('.shopping-item', { hasText: 'ground cumin' })).toHaveCount(1);
  });
});
