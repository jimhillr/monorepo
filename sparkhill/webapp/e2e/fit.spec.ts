import { expect, test } from '@playwright/test';

/**
 * On a phone-sized screen every default word fits the practice canvas and
 * passes when traced along its demonstration. A long word used to be
 * scaled only to the guide lines' height, so "have" ran off a 342 px canvas
 * and couldn't be traced (found by the 2026-11-29 perf-budget audit).
 */

/** DEFAULT_WORD_SEQUENCES in src/state.rs. */
const DEFAULT_WORDS = ['hi', 'have', 'fun'];

type Point = { x: number; y: number; type?: string };

test.use({ viewport: { width: 390, height: 844 } });

for (const word of DEFAULT_WORDS) {
  test(`"${word}" fits a phone's canvas and can be traced @req:SPRK-003 @req:SPRK-004`, async ({ page }) => {
    await page.goto(`/word?practice=${word}`);
    await expect(page.getByText('Welcome!')).toBeVisible();
    await page.getByRole('button', { name: 'Start' }).click();
    await page.getByRole('button', { name: "I'm Ready to Try" }).click();

    const canvas = page.locator('#eel-canvas');
    const box = await canvas.boundingBox();
    if (!box) throw new Error('the canvas is not on the page');
    const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
    expect(path.length).toBeGreaterThan(0);
    const xs = path.map((p) => p.x);
    expect(Math.min(...xs)).toBeGreaterThanOrEqual(0);
    expect(Math.max(...xs)).toBeLessThanOrEqual(box.width);

    for (const p of path) {
      await page.mouse.move(box.x + p.x, box.y + p.y);
      if (p.type === 'start') await page.mouse.down();
      if (p.type === 'end') await page.mouse.up();
    }
    await page.getByRole('button', { name: '✓' }).click();
    await expect(page.getByText('Great job!')).toBeVisible();
  });
}
