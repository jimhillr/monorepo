import { expect } from '@playwright/test';
import { test } from './app';
import { pageReady } from './nav';

/**
 * A real recipe shows its USDA safe internal temperature and the major
 * allergens worked out from its ingredients, above the ingredients, and says
 * when it is not yet kitchen-tested (COOK-016).
 *
 * Day 344 is Greek Lemon Chicken and Potatoes, a draft with chicken thighs
 * and feta. Placeholders show none of it (cookbook_core::safety tests).
 */
test.describe('Recipe safety', { tag: ['@req:COOK-016', '@smoke'] }, () => {
  test('a chicken recipe shows its safe temperature, allergens and draft note', async ({ page }) => {
    await page.goto('/recipe/344');
    await pageReady(page);

    const safety = page.locator('.recipe-safety');
    await expect(safety.locator('.recipe-safe-temperature')).toContainText(
      'Safe internal temperature: 165°F (74°C) for the chicken',
    );
    await expect(safety.locator('.recipe-allergens')).toHaveText('Contains: milk');
    await expect(safety.locator('.recipe-safety-caveat')).toContainText('check the labels');
    await expect(safety.locator('.recipe-draft-note')).toContainText('Not yet kitchen-tested');

    const safetyBox = await safety.boundingBox();
    const ingredientsBox = await page.getByRole('heading', { name: 'Ingredients' }).boundingBox();
    expect(safetyBox!.y).toBeLessThan(ingredientsBox!.y);
  });

  test('a recipe with a bought product says which allergens to check its label for', async ({ page }) => {
    await page.goto('/recipe/66');
    await pageReady(page);

    await expect(page.locator('.recipe-label-check')).toHaveText(
      'Check the label for: shellfish (curry paste)',
    );
  });

  test('the book says once to check the labels', async ({ page }) => {
    await page.goto('/book/2');
    await expect(page.locator('.book-safety-caveat')).toHaveCount(1);
    await expect(page.locator('.book-safety-caveat')).toContainText('check the labels');
  });

  test('the book prints the allergens and safe temperature on the recipe page', async ({ page }) => {
    await page.goto('/book');
    await expect(page.locator('.book-sheet.is-current')).toBeVisible();

    const sheet = page.locator('.book-sheet', {
      has: page.locator('.book-recipe-title', { hasText: 'Greek Lemon Chicken and Potatoes' }),
    });
    await expect(sheet.locator('.book-safety')).toHaveText(
      'Contains: milk · Safe temperature: 165°F (74°C) for the chicken',
    );
  });
});
