import { expect, test } from './csp';

/**
 * The who-is-using menu (src/components/actor_chip.rs) closes as people
 * expect: with Escape, from the chip or from inside, and with a press
 * anywhere else, which does nothing more. Focus goes back to the chip.
 */
test('Escape or a press elsewhere closes the who-is-using menu, and focus goes back to its chip @req:SPRK-010', async ({ page }) => {
  await page.goto('/');
  const chip = page.locator('#main .actor-chip');
  const signIn = page.locator('.actor-menu').getByRole('link', { name: 'Sign in' });
  const closed = async () => {
    await expect(signIn).toBeHidden();
    await expect(chip).toBeFocused();
    await expect(chip).toHaveAttribute('aria-expanded', 'false');
  };

  await chip.click();
  await expect(signIn).toBeVisible();
  await expect(chip).toBeFocused();
  await page.keyboard.press('Escape');
  await closed();

  await page.keyboard.press('Enter');
  await expect(signIn).toBeVisible();
  await page.keyboard.press('Tab');
  await expect(signIn).toBeFocused();
  await page.keyboard.press('Escape');
  await closed();

  // A press on the page's own button only closes the menu.
  await chip.click();
  await expect(signIn).toBeVisible();
  const begin = (await page.locator('#main .btn-begin').boundingBox())!;
  await page.mouse.click(begin.x + begin.width / 2, begin.y + begin.height / 2);
  await closed();
  expect(new URL(page.url()).pathname).toBe('/');

  // And the chip itself still closes it.
  await chip.click();
  await expect(signIn).toBeVisible();
  await chip.click({ force: true });
  await closed();

  // An item still does its job.
  await chip.click();
  await signIn.click();
  await expect(page).toHaveURL(/\/sign-in$/);
  await expect(signIn).toBeHidden();
});
