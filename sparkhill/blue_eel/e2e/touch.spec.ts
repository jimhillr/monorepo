import { expect, test, type Page } from './csp';
import { saveSettings } from './settings-panel';
import { Fingers, PEN, traceByTouch } from './touch';

/**
 * Tracing with a finger (SPRK-007, E2E-004 in standards decision 0053):
 * learners trace on a phone or tablet, so these tests send real touch
 * input, not the mouse that trace.ts uses. They run in the phone-size
 * project, the one with a touch screen.
 */

test.skip(({ hasTouch }) => !hasTouch, 'needs a touch screen (the phone-size project)');
test.skip(({ browserName }) => browserName !== 'chromium', 'touches go through Chromium DevTools (e2e/touch.ts)');

type Point = { x: number; y: number; type?: string };

/** Where the page is scrolled to and how far it is zoomed. */
const view = (page: Page) =>
  page.evaluate(() => ({
    x: window.scrollX,
    y: window.scrollY,
    scale: window.visualViewport?.scale ?? 1,
    top: window.visualViewport?.offsetTop ?? 0,
    left: window.visualViewport?.offsetLeft ?? 0,
  }));

const recordedPath = (page: Page) =>
  page.evaluate(() => (window as any).eelCanvas.recordedPath() as Point[]);

/** Opens practice of `sequence` for a learner, ready for the first demonstration. */
async function openPractice(page: Page, sequence: string): Promise<void> {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Ada', sequence });
  await page.getByRole('button', { name: 'Start' }).tap();
  await expect(page.getByRole('button', { name: "I'm Ready to Try" })).toBeVisible();
}

test('a learner traces a letter with a finger, and the page neither scrolls nor zooms @req:SPRK-007', async ({ page }) => {
  await openPractice(page, 'b');
  const fingers = await Fingers.on(page);
  const before = await view(page);
  await traceByTouch(page, fingers, {
    done: false,
    between: async () => expect(await view(page)).toEqual(before),
  });
  expect(await view(page)).toEqual(before);
  const path = await recordedPath(page);
  expect(path.filter((p) => p.type === 'start').length).toBe(path.filter((p) => p.type === 'end').length);
  await page.getByRole('button', { name: 'Done' }).tap();
  await expect(page.getByText('Great job!')).toBeVisible();
});

test('a palm resting on the canvas while tracing does not spoil the letter @req:SPRK-007', async ({ page }) => {
  await openPractice(page, 't');
  const fingers = await Fingers.on(page);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const PALM = 2;
  const palm = { x: box.x + box.width * 0.9, y: box.y + box.height * 0.95 };
  let strokes = 0;
  await traceByTouch(page, fingers, {
    done: false,
    between: async (stroke) => {
      strokes = stroke + 1;
      // The palm lands once the first stroke has begun and stays down,
      // shifting a little, through every later stroke.
      if (stroke === 0) await fingers.press(PALM, palm.x, palm.y);
      else await fingers.move(PALM, palm.x - 3, palm.y + 2);
    },
  });
  expect(strokes).toBeGreaterThan(1);
  await fingers.lift(PALM);
  const path = await recordedPath(page);
  // Only the drawing finger left ink: one start and one end per stroke, and
  // nothing near where the palm rests.
  expect(path.filter((p) => p.type === 'start').length).toBe(strokes);
  expect(path.filter((p) => p.type === 'end').length).toBe(strokes);
  expect(path.filter((p) => Math.abs(p.x - box.width * 0.9) < 8 && Math.abs(p.y - box.height * 0.95) < 8)).toEqual([]);
  await page.getByRole('button', { name: 'Done' }).tap();
  await expect(page.getByText('Great job!')).toBeVisible();
});

test('a palm that lifts mid-stroke does not end the stroke @req:SPRK-007', async ({ page }) => {
  await openPractice(page, 'o');
  const fingers = await Fingers.on(page);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const PALM = 2;
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  const at = (fx: number, fy: number) => [box.x + box.width * fx, box.y + box.height * fy] as const;
  await fingers.press(PEN, ...at(0.3, 0.5));
  await fingers.press(PALM, ...at(0.9, 0.95));
  await fingers.move(PEN, ...at(0.4, 0.5));
  await fingers.lift(PALM);
  await fingers.move(PEN, ...at(0.5, 0.5));
  await fingers.lift(PEN);
  const path = await recordedPath(page);
  expect(path.map((p) => p.type ?? 'move')).toEqual(['start', 'move', 'move', 'end']);
  expect(path[0].x).toBeCloseTo(box.width * 0.3, 0);
});

test('a palm resting on the canvas before the finger touches does not spoil the letter @req:SPRK-007', async ({ page }) => {
  // An i, so the finger both draws a stroke and taps a dot past the palm.
  await openPractice(page, 'i');
  const fingers = await Fingers.on(page);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const PALM = 2;
  const palm = { x: box.x + box.width * 0.9, y: box.y + box.height * 0.95 };
  let strokes = 0;
  await traceByTouch(page, fingers, {
    done: false,
    // The palm lands first, and shifts a little before the finger does.
    ready: async () => {
      await fingers.press(PALM, palm.x, palm.y);
      await fingers.move(PALM, palm.x - 2, palm.y + 1);
    },
    between: async (stroke) => {
      strokes = stroke + 1;
      await fingers.move(PALM, palm.x - 4 + stroke, palm.y + 2);
    },
  });
  expect(strokes).toBeGreaterThan(1);
  await fingers.lift(PALM);
  const path = await recordedPath(page);
  // Only the drawing finger left marks: the palm's start was wiped.
  expect(path.filter((p) => p.type === 'start').length).toBe(strokes);
  expect(path.filter((p) => p.type === 'end').length).toBe(strokes);
  expect(path.filter((p) => Math.abs(p.x - box.width * 0.9) < 12 && Math.abs(p.y - box.height * 0.95) < 12)).toEqual([]);
  await page.getByRole('button', { name: 'Done' }).tap();
  await expect(page.getByText('Great job!')).toBeVisible();
});

test('a finger that taps while a palm rests first leaves a dot, not the palm @req:SPRK-007', async ({ page }) => {
  await openPractice(page, 'o');
  const fingers = await Fingers.on(page);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const PALM = 2;
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  const at = (fx: number, fy: number) => [box.x + box.width * fx, box.y + box.height * fy] as const;
  await fingers.press(PALM, ...at(0.9, 0.95));
  await fingers.press(PEN, ...at(0.3, 0.4));
  await fingers.lift(PEN);
  // The palm stays down, and moving it now draws nothing.
  await fingers.move(PALM, ...at(0.7, 0.95));
  await fingers.lift(PALM);
  const path = await recordedPath(page);
  expect(path.map((p) => p.type)).toEqual(['start', 'end']);
  expect(path[0].x).toBeCloseTo(box.width * 0.3, 0);
  expect(path[0].y).toBeCloseTo(box.height * 0.4, 0);
});

test('a broad palm never draws, even when it lands first and slides @req:SPRK-007', async ({ page }) => {
  await openPractice(page, 'o');
  const fingers = await Fingers.on(page);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const PALM = 2;
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  const at = (fx: number, fy: number) => [box.x + box.width * fx, box.y + box.height * fy] as const;
  // A touch the browser reports 60 px across each way is a palm.
  await fingers.press(PALM, ...at(0.9, 0.9), 60);
  await fingers.move(PALM, ...at(0.7, 0.9));
  await fingers.press(PEN, ...at(0.3, 0.5));
  await fingers.move(PEN, ...at(0.4, 0.5));
  await fingers.move(PALM, ...at(0.6, 0.9));
  await fingers.move(PEN, ...at(0.5, 0.5));
  await fingers.lift(PEN);
  await fingers.lift(PALM);
  const path = await recordedPath(page);
  expect(path.map((p) => p.type ?? 'move')).toEqual(['start', 'move', 'move', 'end']);
  expect(path[0].x).toBeCloseTo(box.width * 0.3, 0);
});

test('a finger that has started its stroke keeps it when a touch lands and moves @req:SPRK-007', async ({ page }) => {
  await openPractice(page, 'o');
  const fingers = await Fingers.on(page);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const OTHER = 2;
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  const at = (fx: number, fy: number) => [box.x + box.width * fx, box.y + box.height * fy] as const;
  await fingers.press(PEN, ...at(0.3, 0.5));
  await fingers.move(PEN, ...at(0.4, 0.5));
  await fingers.press(OTHER, ...at(0.8, 0.8));
  await fingers.move(OTHER, ...at(0.6, 0.8));
  await fingers.move(PEN, ...at(0.5, 0.5));
  await fingers.lift(OTHER);
  await fingers.lift(PEN);
  const path = await recordedPath(page);
  expect(path.map((p) => p.type ?? 'move')).toEqual(['start', 'move', 'move', 'end']);
  expect(path[0].x).toBeCloseTo(box.width * 0.3, 0);
});

test('a stroke ends where the finger leaves the canvas, and the page does not scroll @req:SPRK-007', async ({ page }) => {
  await openPractice(page, 'o');
  const fingers = await Fingers.on(page);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  const before = await view(page);
  const x = box.x + box.width / 2;
  // Down from the middle, off the bottom of the canvas, and back up onto it.
  await fingers.press(PEN, x, box.y + box.height / 2);
  for (const f of [0.6, 0.7, 0.8, 0.9, 1.05, 1.15, 1.2]) await fingers.move(PEN, x, box.y + box.height * f);
  expect(await view(page)).toEqual(before);
  for (const f of [0.9, 0.7]) await fingers.move(PEN, x, box.y + box.height * f);
  await fingers.lift(PEN);
  expect(await view(page)).toEqual(before);
  const path = await recordedPath(page);
  expect(path[0].type).toBe('start');
  expect(path[path.length - 1].type).toBe('end');
  expect(path.filter((p) => p.type === 'start').length).toBe(1);
  for (const p of path) {
    expect(p.y).toBeLessThanOrEqual(box.height);
    expect(p.y).toBeGreaterThanOrEqual(0);
  }
});
