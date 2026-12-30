import { expect, type Page } from '@playwright/test';

/** What someone turned away reads (src/components/age.rs). */
export const TURNED_AWAY = "We can't set up an account for you.";

/** Answers what year they were born with `year`, and presses `button`. */
export async function answerAge(page: Page, year: number, button = 'Continue'): Promise<void> {
  await page.getByLabel('What year were you born?').fill(String(year));
  await page.getByRole('button', { name: button, exact: true }).click();
}

/** Someone born in `year` makes an account from the landing page, on to the sign-up form. */
export async function createAccount(page: Page, year: number): Promise<void> {
  await page.goto('/');
  await page.getByRole('link', { name: 'Create a free account' }).click();
  await answerAge(page, year, 'Create an account');
}

/** The year was given before the account was made, so set-up doesn't ask it. */
export async function expectNotAskedAgain(page: Page): Promise<void> {
  await expect(page.getByText('You already said what year you were born')).toBeVisible();
  await expect(page.getByLabel('What year were you born?')).toHaveCount(0);
}
