import { expect, test, type Page } from '@playwright/test';
import { saveSettings } from './settings-panel';

/**
 * The font mode (src/modes.rs): a domain expert can switch all of Blue
 * Eel's words to its own letters font, built from the letter files
 * (src/font.rs). Without it, the device's own font is used and the font
 * file is never fetched.
 */

/** The font family of the header's "Blue Eel", or "" before it is drawn. */
const family = (page: Page) =>
  page.evaluate(() => {
    const title = document.querySelector('header a');
    return title ? getComputedStyle(title).fontFamily : '';
  });

test('the letters font is off unless an expert turns it on, and is never fetched then', async ({ page }) => {
  const fetched: string[] = [];
  page.on('request', r => { if (r.url().endsWith('.ttf')) fetched.push(r.url()); });
  await page.goto('/letter');
  await saveSettings(page, { student: 'Learner' });
  expect(await family(page)).not.toContain('Blue Eel Letters');
  await page.waitForTimeout(300);
  expect(fetched).toEqual([]);
});

test('with the font mode on, every word uses Blue Eel\'s letters', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', font: 'letters' });
  await expect.poll(() => family(page)).toContain('Blue Eel Letters');
  await page.evaluate(() => document.fonts.ready);
  expect(await page.evaluate(() => document.fonts.check("16px 'Blue Eel Letters'"))).toBe(true);
  const button = await page.getByRole('button', { name: 'Start' }).evaluate(b => getComputedStyle(b).fontFamily);
  expect(button).toContain('Blue Eel Letters');

  // The choice is kept for the student, so it stays after a reload.
  await page.goto('/');
  await expect.poll(() => family(page)).toContain('Blue Eel Letters');
});
