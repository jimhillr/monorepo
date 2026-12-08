import { expect, test, type Page } from '@playwright/test';

/**
 * Turning a phone or tablet while practicing refits the canvas
 * (src/canvas_js.rs `refit`): its bitmap matches its new box, and the
 * letter is traced right where it is shown at the new size (SPRK-003,
 * SPRK-007). Before, the bitmap kept its old size, the guide lines and
 * letter ran off-screen and a right tracing got "Try again!".
 */

type Point = { x: number; y: number; type?: string };

const PORTRAIT = { width: 390, height: 844 };
const LANDSCAPE = { width: 844, height: 390 };

test.use({ viewport: PORTRAIT });

/** Turns the phone, then waits until the canvas's bitmap fits its box. */
async function turn(page: Page, size: { width: number; height: number }): Promise<void> {
  await page.setViewportSize(size);
  await expect
    .poll(() =>
      page.locator('#eel-canvas').evaluate((c: HTMLCanvasElement) =>
        c.width === Math.round(c.clientWidth * devicePixelRatio) &&
        c.height === Math.round(c.clientHeight * devicePixelRatio) &&
        c.clientWidth > 0,
      ),
    )
    .toBe(true);
}

/** Traces the letter on show along its demonstration and presses ✓. */
async function traceRight(page: Page): Promise<void> {
  const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
  expect(path.length).toBeGreaterThan(0);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  for (const p of path) {
    expect(p.x).toBeGreaterThanOrEqual(0);
    expect(p.x).toBeLessThanOrEqual(box.width);
    expect(p.y).toBeGreaterThanOrEqual(0);
    expect(p.y).toBeLessThanOrEqual(box.height);
    await page.mouse.move(box.x + p.x, box.y + p.y);
    if (p.type === 'start') await page.mouse.down();
    if (p.type === 'end') await page.mouse.up();
  }
  await page.getByRole('button', { name: 'Done' }).click();
}

test('turning the phone mid-letter refits the canvas and a right tracing still passes @smoke @req:SPRK-003 @req:SPRK-007 @eval:turning-the-phone-refits-the-canvas', async ({ page }) => {
  await page.goto('/letter?practice=b');
  await page.getByRole('button', { name: 'Start' }).click();
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  await turn(page, LANDSCAPE);
  await traceRight(page);
  await expect(page.getByText('Great job!')).toBeVisible();
});

test('turning the phone during the demonstration refits it, and a right tracing passes @req:SPRK-003 @req:SPRK-007 @eval:turning-the-phone-refits-the-canvas', async ({ page }) => {
  await page.goto('/word?practice=have');
  await page.getByRole('button', { name: 'Start' }).click();
  await turn(page, LANDSCAPE);
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  await traceRight(page);
  await expect(page.getByText('Great job!')).toBeVisible();

  // And back to portrait, on the next try.
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  await turn(page, PORTRAIT);
  await traceRight(page);
  await expect(page.getByText(/Great job!|Amazing!/)).toBeVisible();
});

test('the canvas keeps its size from the demonstration to drawing, so no stroke is dropped @req:SPRK-003 @eval:canvas-keeps-its-size', async ({ page }) => {
  const size = () =>
    page.locator('#eel-canvas').evaluate((c: HTMLCanvasElement) => `${c.clientWidth}x${c.clientHeight}`);
  await page.goto('/letter?practice=b');
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
  const before = await size();
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  await expect(page.getByRole('button', { name: 'Done' })).toBeVisible();
  expect(await size()).toBe(before);
});
