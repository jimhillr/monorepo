import { test, expect } from '@playwright/test';
import { pageReady } from './nav';

/**
 * Each weekly plan names its theme and lists the staples the week assumes are
 * in the kitchen (COOK-008), shown above the shopping list on the plan page.
 */
test.describe('Plan theme and kitchen staples', { tag: '@req:COOK-008' }, () => {
  test('shows the week theme and kitchen staples above the shopping list', async ({ page }) => {
    await page.goto('/plan/1');
    await pageReady(page);

    const theme = page.locator('.plan-theme');
    const staplesSection = page.locator('.plan-staples');
    const shoppingList = page.locator('.plan-shopping-list');

    await expect(theme).toBeVisible();
    await expect(theme).toContainText('Theme:');
    await expect(staplesSection.getByRole('heading', { name: 'Kitchen Staples' })).toBeVisible();

    const stapleItems = staplesSection.locator('.staple-item');
    await expect(stapleItems).toHaveCount(4);
    await expect(stapleItems).toHaveText([
      'Olive oil',
      'Kosher salt',
      'Black pepper',
      'Garlic',
    ]);

    const themeBox = await theme.boundingBox();
    const staplesBox = await staplesSection.boundingBox();
    const shoppingBox = await shoppingList.boundingBox();

    expect(themeBox).not.toBeNull();
    expect(staplesBox).not.toBeNull();
    expect(shoppingBox).not.toBeNull();
    expect(themeBox!.y).toBeLessThan(staplesBox!.y);
    expect(staplesBox!.y).toBeLessThan(shoppingBox!.y);
  });
});
