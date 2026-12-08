import { expect, test, type Page } from '@playwright/test';
import { saveSettings } from './settings-panel';

/**
 * Begin opens the level the learner reached, and a level finished before
 * Go was pressed still says they are ready for the next one
 * (src/place.rs), so a learner who comes back carries on where they left
 * off, as the user guide promises.
 */

type Point = { x: number; y: number; type?: string };

/** Times b must be traced right first time to be stable (STABILIZE_COUNT). */
const STABILIZE_COUNT = 3;

/** Starts the level and waits for the first demonstration. */
async function start(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
}

/** Traces the letter on show right until the level (with this technique) is done. */
async function finishRound(page: Page): Promise<void> {
  for (let i = 0; i < STABILIZE_COUNT; i++) {
    await page.getByRole('button', { name: "I'm Ready to Try" }).click();
    const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
    const box = await page.locator('#eel-canvas').boundingBox();
    if (!box) throw new Error('the canvas is not on the page');
    for (const p of path) {
      await page.mouse.move(box.x + p.x, box.y + p.y);
      if (p.type === 'start') await page.mouse.down();
      if (p.type === 'end') await page.mouse.up();
    }
    await page.getByRole('button', { name: 'Done' }).click();
  }
  await expect(page.getByText('You are ready for the next level!')).toBeVisible();
}

test('a learner past the letters comes back and Begin opens the words @smoke @req:SPRK-005 @eval:begin-opens-the-learners-level', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { student: 'Ada', sequence: 'b' });
  await page.getByRole('link', { name: 'Begin' }).click();
  await expect(page).toHaveURL(/\/letter$/);
  await start(page);
  for (const round of ['Tracing', 'Pattern', 'Freeform']) {
    expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe(round);
    await finishRound(page);
    await page.getByRole('button', { name: 'Go' }).click();
  }
  await expect(page).toHaveURL(/\/word$/);

  // Another day: back on the home page, Begin carries on with the words.
  await page.goto('/');
  await expect(page.getByRole('link', { name: 'Begin' })).toHaveAttribute('href', '/word');
  await page.getByRole('link', { name: 'Begin' }).click();
  await expect(page).toHaveURL(/\/word$/);

  // Another learner on the same device starts with the letters.
  await page.goto('/');
  await saveSettings(page, { student: 'Bo' });
  await expect(page.getByRole('link', { name: 'Begin' })).toHaveAttribute('href', '/letter');
  await page.getByRole('link', { name: 'Begin' }).click();
  await expect(page).toHaveURL(/\/letter$/);
});

test('a level finished before Go is still ready for the next round after a reload @req:SPRK-005 @eval:begin-opens-the-learners-level', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { sequence: 'b' });
  await page.getByRole('link', { name: 'Begin' }).click();
  await start(page);
  await finishRound(page);

  await page.reload();
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByText('You are ready for the next level!')).toBeVisible();
  await page.getByRole('button', { name: 'Go' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe('Pattern');
});
