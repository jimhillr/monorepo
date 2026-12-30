import { expect, test, type Page } from './csp';
import { openLeftBar, openSettings } from './settings-panel';

/**
 * A link changes the page inside the app, which a browser says nothing
 * about, so the app moves focus to the new page (src/main.rs): a screen
 * reader reads it, and Tab goes on from there. By keyboard, for the home
 * page's button, a link in the menu and Save in Practice settings.
 */

const EVAL = '@req:SPRK-010 @eval:new-page-takes-focus';

/** The new page has focus, and the page is still at its top. */
async function expectAtNewPage(page: Page): Promise<void> {
  await expect(page.locator('main#content')).toBeFocused();
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
}

test(`Try a letter moves focus to the letter ${EVAL}`, async ({ page }) => {
  await page.goto('/');
  const button = page.getByRole('link', { name: 'Try a letter' });
  await expect(button).toBeVisible();
  // Not on the first load, where the browser starts at the top itself.
  await expect(page.locator('main#content')).not.toBeFocused();
  await button.focus();
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/letter$/);
  await expectAtNewPage(page);
  // Tab goes on into the page, not back to the top of the document.
  await page.keyboard.press('Tab');
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeFocused();
});

test(`a link in the menu, then Save, move focus to the page they open ${EVAL}`, async ({ page }) => {
  await page.goto('/word');
  await openLeftBar(page);
  await page.getByRole('navigation', { name: 'Views' }).getByRole('link', { name: /Practice settings/ }).focus();
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/settings$/);
  await expectAtNewPage(page);

  const panel = page.getByRole('region', { name: 'Practice settings' });
  await panel.getByRole('button', { name: 'Save' }).focus();
  await page.keyboard.press('Enter');
  await expect(page).toHaveURL(/\/word$/);
  await expectAtNewPage(page);
});

test(`a link from far down a page opens the next one at its top ${EVAL}`, async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 600 });
  await page.goto('/privacy');
  await page.locator('#main').getByRole('link', { name: 'Back to Blue Eel' }).click();
  await expect(page).toHaveURL(/\/$/);
  await expectAtNewPage(page);
  // Focus typed into is never taken: the settings keep it as they load.
  const settings = await openSettings(page);
  await settings.getByLabel('Student').fill('Ada');
  await expect(settings.getByLabel('Student')).toBeFocused();
});
