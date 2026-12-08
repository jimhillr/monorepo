import { expect, test } from '@playwright/test';

/**
 * Every default word fits a phone's canvas and can be traced there
 * (src/canvas_js.rs draws the guide lines closer together for a word too
 * wide for the canvas, and src/state.rs DEFAULT_WORD_SEQUENCES lists the
 * words). Before, "have" and "fun" ran off a 342 px canvas and tracing them
 * where they were shown got "Try again!".
 */

type Point = { x: number; y: number; type?: string };

const DEFAULT_WORDS = ['hi', 'have', 'fun'];

test.use({ viewport: { width: 390, height: 844 } });

for (const word of DEFAULT_WORDS) {
  test(`"${word}" fits a phone's canvas and traces right @smoke @req:SPRK-004 @req:SPRK-003 @eval:go-through-every-level`, async ({ page }) => {
    await page.goto(`/word?practice=${word}`);
    await page.getByRole('button', { name: 'Start' }).click();
    await page.getByRole('button', { name: "I'm Ready to Try" }).click();

    const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
    expect(path.length).toBeGreaterThan(0);
    const box = await page.locator('#eel-canvas').boundingBox();
    if (!box) throw new Error('the canvas is not on the page');
    for (const p of path) {
      expect(p.x, `"${word}" stays on the canvas`).toBeGreaterThanOrEqual(0);
      expect(p.x, `"${word}" stays on the canvas`).toBeLessThanOrEqual(box.width);
    }

    for (const p of path) {
      await page.mouse.move(box.x + p.x, box.y + p.y);
      if (p.type === 'start') await page.mouse.down();
      if (p.type === 'end') await page.mouse.up();
    }
    await page.getByRole('button', { name: 'Done' }).click();
    await expect(page.getByText('Great job!')).toBeVisible();
  });
}
