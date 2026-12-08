import { expect, test, type Page } from '@playwright/test';
import { saveSettings } from './settings-panel';

/**
 * The practice techniques (src/technique.rs), as on the live app: Tracing
 * animates every stroke, Pattern shows only each stroke's start and end
 * dots, which stay while the learner draws, and Freeform shows nothing.
 * The canvas's pixels are read back to check what it shows.
 */

type Point = { x: number; y: number; type?: string };

/** The start dot's fill and the demonstration's stroke color (canvas_js.rs). */
const START_GREEN = [0x5a, 0x81, 0x00];
const EEL_TEAL = [0x18, 0xb7, 0xbe];

/** The demonstration's path, in canvas pixels. */
async function demonstration(page: Page): Promise<Point[]> {
  return page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
}

/** The canvas pixel's color at each point, as [r, g, b]. */
async function colors(page: Page, points: Point[]): Promise<number[][]> {
  return page.evaluate((pts) => {
    const canvas = document.getElementById('eel-canvas') as HTMLCanvasElement;
    const ctx = canvas.getContext('2d')!;
    // Points are in CSS pixels; the bitmap is devicePixelRatio times larger.
    const at = (v: number) => Math.round(v * devicePixelRatio);
    return pts.map((p) => Array.from(ctx.getImageData(at(p.x), at(p.y), 1, 1).data.slice(0, 3)));
  }, points);
}

/** Whether `rgb` is within a few levels of `want` (anti-aliasing aside). */
function near(rgb: number[], want: number[]): boolean {
  return rgb.every((c, i) => Math.abs(c - want[i]) <= 8);
}

/** Starts the level and waits until the learner can try. */
async function start(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'Start' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
}

/** Draws `path` with the mouse and presses ✓. */
async function traceAndCheck(page: Page, path: Point[]): Promise<void> {
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  for (const p of path) {
    await page.mouse.move(box.x + p.x, box.y + p.y);
    if (p.type === 'start') await page.mouse.down();
    if (p.type === 'end') await page.mouse.up();
  }
  await page.getByRole('button', { name: 'Done' }).click();
}

test('Pattern picked in the settings keeps the start dots while the learner draws @smoke @req:SPRK-009 @eval:techniques-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { technique: 'Pattern' });
  await page.getByRole('link', { name: 'Begin' }).click();
  await expect(page).toHaveURL(/\/letter$/);
  await start(page);
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe('Pattern');
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();

  const path = await demonstration(page);
  const starts = path.filter((p) => p.type === 'start');
  expect(starts.length).toBeGreaterThan(0);
  for (const rgb of await colors(page, starts)) {
    expect(near(rgb, START_GREEN), `start dot color ${rgb}`).toBe(true);
  }

  await traceAndCheck(page, path);
  await expect(page.getByText('Great job!')).toBeVisible();
});

test('after Tracing the learner draws between the dots, and can hide them to try freeform @smoke @req:SPRK-009 @eval:techniques-in-the-browser', async ({ page }) => {
  await page.goto('/letter?practice=b,c&tech=Tracing');
  await start(page);
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();

  // The dots stay, as in Pattern; the demonstration's ink is gone.
  const path = await demonstration(page);
  const starts = path.filter((p) => p.type === 'start');
  for (const rgb of await colors(page, starts)) {
    expect(near(rgb, START_GREEN), `start dot color ${rgb}`).toBe(true);
  }
  const middle = path.filter((p) => !p.type);
  const shown = (await colors(page, middle)).filter((rgb) => near(rgb, EEL_TEAL));
  expect(shown.length, 'demonstration ink still on the canvas').toBe(0);

  // "Hide dots" clears them; "Show dots" brings them back.
  await page.getByRole('button', { name: 'Hide dots' }).click();
  for (const rgb of await colors(page, starts)) {
    expect(near(rgb, START_GREEN), `start dot at ${rgb}`).toBe(false);
  }
  await page.getByRole('button', { name: 'Show dots' }).click();
  for (const rgb of await colors(page, starts)) {
    expect(near(rgb, START_GREEN), `start dot color ${rgb}`).toBe(true);
  }

  // Freeform still passes a letter written right, and the next letter
  // brings the dots back.
  await page.getByRole('button', { name: 'Hide dots' }).click();
  await traceAndCheck(page, path);
  await expect(page.getByText('Great job!')).toBeVisible();
  await expect(page.locator('main b')).toHaveText('c');
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  await expect(page.getByRole('button', { name: 'Hide dots' })).toBeVisible();
});

test('Freeform has no dots button @req:SPRK-009 @eval:techniques-in-the-browser', async ({ page }) => {
  await page.goto('/letter?practice=b&tech=Freeform');
  await start(page);
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  await expect(page.getByRole('button', { name: 'Done' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Hide dots' })).toHaveCount(0);
});

test('Freeform shows no demonstration and still passes a letter written right @req:SPRK-009 @eval:techniques-in-the-browser', async ({ page }) => {
  await page.goto('/letter?practice=b,c&tech=Freeform');
  await start(page);
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe('Freeform');
  const path = await demonstration(page);
  expect(path.length).toBeGreaterThan(0);
  for (const rgb of await colors(page, path)) {
    expect(near(rgb, EEL_TEAL), `demonstration ink at ${rgb}`).toBe(false);
    expect(near(rgb, START_GREEN), `start dot at ${rgb}`).toBe(false);
  }

  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
  await traceAndCheck(page, path);
  await expect(page.getByText('Great job!')).toBeVisible();
  await expect(page.locator('main b')).toHaveText('c');
});

test('Tracing is the default and the chosen technique is remembered @req:SPRK-009 @eval:techniques-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByLabel('Technique')).toHaveValue('Tracing');
  await page.keyboard.press('Escape');
  await saveSettings(page, { technique: 'Freeform' });
  await page.reload();
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByLabel('Technique')).toHaveValue('Freeform');
});

/** Traces the letter on show along its demonstration, `times` times, until the level ends. */
async function finishWith(page: Page, technique: string, times: number): Promise<void> {
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe(technique);
  for (let i = 0; i < times; i++) {
    await page.getByRole('button', { name: "I'm Ready to Try" }).click();
    await traceAndCheck(page, await demonstration(page));
  }
  await expect(page.getByText('You are ready for the next level!')).toBeVisible();
}

test('"Go" after a level done with Tracing starts it again with Pattern, then Freeform, then opens the next level @smoke @req:SPRK-004 @req:SPRK-009 @eval:go-through-every-technique', async ({ page }) => {
  // Traced right first time 3 times (STABILIZE_COUNT), b is stable.
  await page.goto('/letter?practice=b');
  await start(page);
  await finishWith(page, 'Tracing', 3);

  await page.getByRole('button', { name: 'Go' }).click();
  await expect(page).toHaveURL(/\/letter\?/);
  await expect(page.locator('main b')).toHaveText('b');
  await finishWith(page, 'Pattern', 3);

  await page.getByRole('button', { name: 'Go' }).click();
  await expect(page).toHaveURL(/\/letter\?/);
  await expect(page.locator('main b')).toHaveText('b');
  await finishWith(page, 'Freeform', 3);

  await page.getByRole('button', { name: 'Go' }).click();
  await expect(page).toHaveURL(/\/word$/);
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByLabel('Technique')).toHaveValue('Tracing');
});

test('each learner on a shared tablet keeps their own technique round, and Settings keeps the teacher\'s choice @req:SPRK-009 @req:SPRK-005 @eval:techniques-in-the-browser', async ({ page }) => {
  await page.goto('/');
  await saveSettings(page, { student: 'Ada', sequence: 'b' });
  await page.getByRole('link', { name: 'Begin' }).click();
  await start(page);
  await finishWith(page, 'Tracing', 3);
  await page.getByRole('button', { name: 'Go' }).click();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe('Pattern');

  // Settings still shows the technique levels start with.
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByLabel('Technique')).toHaveValue('Tracing');
  await page.keyboard.press('Escape');

  // Ada comes back to Pattern after a reload; Bo starts with Tracing.
  await page.reload();
  await start(page);
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe('Pattern');
  await saveSettings(page, { student: 'Bo' });
  await start(page);
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe('Tracing');

  // A teacher who picks Freeform for Ada puts her on it straight away.
  await saveSettings(page, { student: 'Ada', technique: 'Freeform' });
  await start(page);
  expect(await page.evaluate(() => (window as any).eelCanvas.technique())).toBe('Freeform');
});
