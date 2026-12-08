import type { Page } from '@playwright/test';

type Point = { x: number; y: number; type?: string };

/**
 * Traces the letter on show along its demonstration and presses ✓. With
 * `backwards`, every stroke is drawn from its end to its start, in the
 * same order. With `again`, the learner is already drawing (after "Try
 * again!"), so there is no "I'm Ready to Try" to press. With `done` false,
 * it leaves ✓ unpressed, so a test can read what the canvas counted for
 * this recording before the next one starts.
 */
export async function trace(page: Page, { backwards = false, again = false, done = true } = {}): Promise<void> {
  if (!again) await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const strokes: Point[][] = [];
  for (const p of path) {
    if (p.type === 'start' || strokes.length === 0) strokes.push([]);
    strokes[strokes.length - 1].push(p);
  }
  for (const stroke of strokes) {
    const points = backwards ? [...stroke].reverse() : stroke;
    await page.mouse.move(box.x + points[0].x, box.y + points[0].y);
    await page.mouse.down();
    for (const p of points.slice(1)) await page.mouse.move(box.x + p.x, box.y + p.y);
    await page.mouse.up();
  }
  if (done) await page.getByRole('button', { name: 'Done' }).click();
}
