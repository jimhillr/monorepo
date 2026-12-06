import { expect, test, type Page } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

/**
 * The live-feedback mode (src/modes.rs, phase 9 of the tracing accuracy
 * plan): with it on, ink that leaves the letter is drawn orange and thin
 * while the learner draws. It is off unless a domain expert turns it on.
 */

/** Draws one stroke along the bottom of the canvas, far below an o. */
async function scribbleBelow(page: Page): Promise<number> {
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const y = box.y + box.height * 0.98;
  await page.mouse.move(box.x + box.width * 0.1, y);
  await page.mouse.down();
  for (let i = 1; i <= 10; i++) await page.mouse.move(box.x + box.width * (0.1 + i * 0.05), y);
  await page.mouse.up();
  return page.evaluate(() => (window as any).eelCanvas.offLetterPoints() as number);
}

test('with live feedback on, ink that leaves the letter is marked as it is drawn @req:SPRK-012', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', sequence: 'o', live: 'on' });
  await page.getByRole('button', { name: 'Start' }).click();
  expect(await scribbleBelow(page)).toBeGreaterThan(0);
});

test('ink on the letter is not marked', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', sequence: 'o', live: 'on' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page);
  await expect(page.getByText('Great job!')).toBeVisible();
  expect(await page.evaluate(() => (window as any).eelCanvas.offLetterPoints())).toBe(0);
});

test('live feedback is off unless an expert turns it on', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Learner', sequence: 'o' });
  await page.getByRole('button', { name: 'Start' }).click();
  expect(await scribbleBelow(page)).toBe(0);
});
