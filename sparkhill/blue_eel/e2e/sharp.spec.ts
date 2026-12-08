import { expect, test } from '@playwright/test';

/**
 * On a dense screen (an iPhone's devicePixelRatio is 3) the canvas bitmap
 * has a pixel per screen pixel, so the lines and strokes are sharp, while
 * points, paths and the tracing check stay in CSS pixels
 * (src/canvas_js.rs, `dpr`).
 */

type Point = { x: number; y: number; type?: string };

test.use({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 3 });

test('the canvas is drawn at the screen\'s density and a right tracing still passes @req:SPRK-003 @req:SPRK-007 @eval:sharp-canvas-on-dense-screens', async ({ page }) => {
  await page.goto('/letter?practice=b');
  await page.getByRole('button', { name: 'Start' }).click();
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();

  const canvas = page.locator('#eel-canvas');
  const size = await canvas.evaluate((c: HTMLCanvasElement) => ({
    width: c.width, height: c.height, cssWidth: c.clientWidth, cssHeight: c.clientHeight,
  }));
  expect(size.width).toBe(Math.round(size.cssWidth * 3));
  expect(size.height).toBe(Math.round(size.cssHeight * 3));

  const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
  const box = await canvas.boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  for (const p of path) {
    expect(p.x).toBeLessThanOrEqual(box.width);
    await page.mouse.move(box.x + p.x, box.y + p.y);
    if (p.type === 'start') await page.mouse.down();
    if (p.type === 'end') await page.mouse.up();
  }
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.getByText('Great job!')).toBeVisible();
});
