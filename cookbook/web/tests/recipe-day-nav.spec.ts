import { expect } from '@playwright/test';
import { test } from './app';

/**
 * Each recipe links to the dinners the plans put on the day before and the day
 * after. Week 53's recipes are out of number order, so the links follow the
 * dates, not the recipe numbers.
 */

const CASES = [
  { day: 10, previous: 9, next: 11 },
  { day: 365, previous: 254, next: 102 },
  { day: 1, previous: 265, next: 2 },
];

/** Sunday 27 December 2026 to Monday 4 January 2027, by recipe day. */
const NEW_YEAR = [364, 270, 271, 254, 365, 102, 272, 265, 1];

test.describe('Recipe previous / next day links', { tag: '@req:COOK-006' }, () => {
  for (const { day, previous, next } of CASES) {
    test(`day ${day} links to days ${previous} and ${next}`, async ({ page }) => {
      await page.clock.setFixedTime(new Date(2026, 11, 31, 12, 0, 0));
      await page.goto(`/recipe/${day}`);
      const dayNav = page.getByRole('navigation', { name: 'Other days' });
      await expect(dayNav.getByRole('link', { name: 'Previous day' }))
        .toHaveAttribute('href', `/recipe/${previous}`);
      await expect(dayNav.getByRole('link', { name: 'Next day' }))
        .toHaveAttribute('href', `/recipe/${next}`);
    });
  }

  test('next and previous go through week 53 in date order', async ({ page }) => {
    await page.clock.setFixedTime(new Date(2026, 11, 27, 12, 0, 0));
    await page.goto(`/recipe/${NEW_YEAR[0]}`);
    const dayNav = page.getByRole('navigation', { name: 'Other days' });
    for (const day of NEW_YEAR.slice(1)) {
      await dayNav.getByRole('link', { name: 'Next day' }).click();
      await expect(page).toHaveURL(`/recipe/${day}`);
    }
    await expect(page.locator('.recipe-when time')).toHaveText('Monday 4 January');
    for (const day of NEW_YEAR.slice(0, -1).reverse()) {
      await dayNav.getByRole('link', { name: 'Previous day' }).click();
      await expect(page).toHaveURL(`/recipe/${day}`);
    }
  });

  test('next and previous move between recipes', async ({ page }) => {
    await page.goto('/recipe/10');
    const heading = page.locator('#content h1');
    await expect(heading).toBeVisible();
    const day10 = await heading.textContent();

    const dayNav = page.getByRole('navigation', { name: 'Other days' });
    await dayNav.getByRole('link', { name: 'Next day' }).click();
    await expect(page).toHaveURL('/recipe/11');
    await expect(heading).not.toHaveText(day10 ?? '');

    await dayNav.getByRole('link', { name: 'Previous day' }).click();
    await expect(page).toHaveURL('/recipe/10');
    await expect(heading).toHaveText(day10 ?? '');
  });
});
