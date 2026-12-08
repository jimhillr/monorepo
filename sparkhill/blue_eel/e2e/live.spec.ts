import { expect, test, type Page } from '@playwright/test';
import { saveSettings } from './settings-panel';
import { trace } from './trace';

const wrongWayPoints = (page: Page) =>
  page.evaluate(() => (window as any).eelCanvas.wrongWayPoints() as number);

/**
 * The live-feedback mode (src/modes.rs, phase 9 of the tracing accuracy
 * plan): with it on, ink that leaves the letter is drawn orange and thin,
 * and ink going the wrong way along it purple and dashed, while the
 * learner draws. It is off unless a domain expert turns it on.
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

test('with live feedback on, ink that leaves the letter is marked as it is drawn @req:SPRK-012 @eval:live-feedback-marks-ink-off-the-letter', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Expert', sequence: 'o', live: 'on' });
  await page.getByRole('button', { name: 'Start' }).click();
  expect(await scribbleBelow(page)).toBeGreaterThan(0);
});

test('ink on the letter is not marked', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Expert', sequence: 'o', live: 'on' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page, { done: false });
  expect(await page.evaluate(() => (window as any).eelCanvas.offLetterPoints())).toBe(0);
  expect(await wrongWayPoints(page)).toBe(0);
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.getByText('Great job!')).toBeVisible();
});

test('with live feedback on, ink going the wrong way along the letter is marked @req:SPRK-012 @eval:live-feedback-marks-ink-off-the-letter', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', sequence: 'o', live: 'on' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page, { backwards: true, done: false });
  expect(await wrongWayPoints(page)).toBeGreaterThan(0);
});

test('a stem drawn down and back up is not marked as the wrong way', async ({ page }) => {
  await page.goto('/letter?modes');
  await saveSettings(page, { student: 'Expert', sequence: 'n', live: 'on' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page, { done: false });
  expect(await wrongWayPoints(page)).toBe(0);
});

test('live feedback is off unless an expert turns it on', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Learner', sequence: 'o' });
  await page.getByRole('button', { name: 'Start' }).click();
  expect(await scribbleBelow(page)).toBe(0);
});

test('live feedback off marks no wrong way either', async ({ page }) => {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Learner', sequence: 'o' });
  await page.getByRole('button', { name: 'Start' }).click();
  await trace(page, { backwards: true, done: false });
  expect(await wrongWayPoints(page)).toBe(0);
});
