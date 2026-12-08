import { expect, test, type Page } from '@playwright/test';

/**
 * The look mode (src/look.rs): a domain expert can switch Blue Eel's pages
 * to the jimhillr design system, in Blue Eel's own teal theme, to try it
 * before it becomes the default. Without it nothing of the design system
 * is added and look.css is never fetched.
 */

/** The look attributes on <html> and the header's background color. */
const look = (page: Page) =>
  page.evaluate(() => {
    const header = document.querySelector('header');
    return {
      theme: document.documentElement.getAttribute('data-theme'),
      look: document.documentElement.getAttribute('data-blueeel-look'),
      added: document.querySelectorAll('head [data-blueeel-look]').length,
      header: header ? getComputedStyle(header).backgroundColor : '',
    };
  });

/** Picks a look in the settings panel; it applies at once, then Save closes it. */
async function pickLook(page: Page, choice: string, student = 'Expert'): Promise<void> {
  await page.getByRole('button', { name: 'Settings' }).click();
  const panel = page.getByRole('dialog', { name: 'Settings' });
  await expect(panel).toBeVisible();
  await panel.getByLabel('Student').fill(student);
  await panel.getByRole('button', { name: 'Save' }).click();
  await expect(panel).toBeHidden();
  await page.getByRole('button', { name: 'Settings' }).click();
  await panel.locator('select[name="look"]').selectOption(choice);
  await panel.getByRole('button', { name: 'Save' }).click();
  await expect(panel).toBeHidden();
}

test('the classic look stays unless an expert picks the design system', async ({ page }) => {
  const fetched: string[] = [];
  page.on('request', r => { if (r.url().endsWith('look.css')) fetched.push(r.url()); });
  await page.goto('/letter');
  await expect(page.getByRole('button', { name: 'Start' })).toBeVisible();
  await expect.poll(async () => (await look(page)).header).not.toBe('');
  const classic = await look(page);
  expect(classic.theme).toBeNull();
  expect(classic.look).toBeNull();
  expect(classic.added).toBe(0);
  // The live app's teal header, #178CA4.
  expect(classic.header).toBe('rgb(23, 140, 164)');
  expect(fetched).toEqual([]);
});

test('the design system look applies, stays for the student and switches back', async ({ page }) => {
  await page.goto('/letter');
  await pickLook(page, 'design-system');
  await expect.poll(async () => (await look(page)).look).toBe('design-system');
  const on = await look(page);
  expect(on.theme).toBe('blueeel');
  // The theme's hero color, #11768c, from design/theme.toml.
  await expect.poll(async () => (await look(page)).header).toBe('rgb(17, 118, 140)');

  // Kept for the student, so it is back after a reload.
  await page.goto('/');
  await expect.poll(async () => (await look(page)).theme).toBe('blueeel');

  await pickLook(page, 'classic');
  await expect.poll(async () => (await look(page)).added).toBe(0);
  const off = await look(page);
  expect(off.theme).toBeNull();
  expect(off.header).toBe('rgb(23, 140, 164)');
});
