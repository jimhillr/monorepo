import { expect, test, type Page } from './csp';
import { saveSettings } from './settings-panel';
import { Fingers } from './touch';

/**
 * People can zoom in on Blue Eel's pages, and the writing area never zooms
 * (SPRK-007, WCAG 1.4.4). Real touches, sent as in touch.spec.ts, so
 * Chromium's own gesture code decides what zooms.
 */

test.skip(({ hasTouch }) => !hasTouch, 'needs a touch screen (the phone-size project)');
test.skip(({ browserName }) => browserName !== 'chromium', 'touches go through Chromium DevTools (e2e/touch.ts)');

type Spot = { x: number; y: number };
type Point = { x: number; y: number; type?: string };

const scale = (page: Page) => page.evaluate(() => window.visualViewport?.scale ?? 1);

const recordedPath = (page: Page) =>
  page.evaluate(() => (window as any).eelCanvas.recordedPath() as Point[]);

/** Long enough after a gesture for the browser to have zoomed, if it was going to. */
const settle = (page: Page) => page.waitForTimeout(500);

/**
 * Two fingers land on `a` and `b` and slide to `toA` and `toB`, a frame at
 * a time, then lift.
 */
async function pinch(page: Page, fingers: Fingers, [a, b]: [Spot, Spot], [toA, toB]: [Spot, Spot]): Promise<void> {
  const STEPS = 12;
  const between = (from: Spot, to: Spot, i: number) =>
    [from.x + ((to.x - from.x) * i) / STEPS, from.y + ((to.y - from.y) * i) / STEPS] as const;
  await fingers.press(1, a.x, a.y);
  await fingers.press(2, b.x, b.y);
  for (let i = 1; i <= STEPS; i++) {
    await fingers.move(1, ...between(a, toA, i));
    await fingers.move(2, ...between(b, toB, i));
    await page.waitForTimeout(16);
  }
  await fingers.lift(1);
  await fingers.lift(2);
  await settle(page);
}

/** Fingers 40 px either side of (x, y), spreading to 140 px: about 3.5 times. */
const spread = (x: number, y: number): [[Spot, Spot], [Spot, Spot]] => [
  [{ x: x - 40, y }, { x: x + 40, y }],
  [{ x: x - 140, y }, { x: x + 140, y }],
];

/** The part of the page on the screen, in page px. */
const onScreen = (page: Page) =>
  page.evaluate(() => {
    const v = window.visualViewport!;
    return { left: v.pageLeft, top: v.pageTop, width: v.width, height: v.height };
  });

/**
 * Pinches in the middle of a zoomed screen until the page is back to its
 * normal size, which takes a second or third pinch from far in. On a zoomed
 * page a touch's place counts from the screen's corner, in page px.
 */
async function zoomBackOut(page: Page, fingers: Fingers): Promise<void> {
  for (let i = 0; i < 4 && (await scale(page)) > 1; i++) {
    const { width, height } = await onScreen(page);
    const at = (part: number) => ({ x: width * part, y: height / 2 });
    await pinch(page, fingers, [at(0.05), at(0.95)], [at(0.45), at(0.55)]);
  }
  expect(await scale(page)).toBe(1);
}

/** Opens practice of `sequence`, ready to draw, and says where its parts are. */
async function openDrawing(page: Page, sequence: string) {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Ada', sequence });
  await page.getByRole('button', { name: 'Start' }).tap();
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  await expect(page.getByRole('button', { name: 'Done' })).toBeVisible();
  const canvas = await page.locator('#eel-canvas').boundingBox();
  const card = await page.locator('.practice-card').boundingBox();
  if (!canvas || !card) throw new Error('the practice page is not drawn');
  const middle = canvas.x + canvas.width / 2;
  return { canvas, middle, inCanvas: canvas.y + canvas.height / 2, inCard: card.y + card.height / 2 };
}

for (const path of ['/', '/letter', '/help', '/privacy', '/sign-in']) {
  test(`two fingers zoom in on ${path} and back out @req:SPRK-007 @eval:pages-zoom-in`, async ({ page }) => {
    await page.goto(path);
    const heading = page.getByRole('heading', { level: 1 }).first();
    await expect(heading).toBeVisible();
    const box = await heading.boundingBox();
    if (!box) throw new Error('the heading is not on the page');
    const fingers = await Fingers.on(page);
    const y = box.y + box.height / 2;
    const [near, apart] = spread(page.viewportSize()!.width / 2, y);
    await pinch(page, fingers, near, apart);
    // WCAG 1.4.4 asks for twice the size.
    expect(await scale(page)).toBeGreaterThanOrEqual(2);
    await zoomBackOut(page, fingers);
  });
}

test('two fingers on the writing area never zoom the page @req:SPRK-007 @eval:writing-area-never-zooms', async ({ page }) => {
  const { canvas, middle, inCanvas, inCard } = await openDrawing(page, 'o');
  const fingers = await Fingers.on(page);
  await pinch(page, fingers, ...spread(middle, inCanvas));
  expect(await scale(page), 'both fingers on it').toBe(1);
  // A stray finger above it while one traces, whichever lands first.
  const onCanvas = { x: middle, y: canvas.y + 60 };
  const onCard = { x: middle, y: inCard };
  const down = { x: middle, y: canvas.y + canvas.height - 20 };
  await pinch(page, fingers, [onCanvas, onCard], [down, onCard]);
  expect(await scale(page), 'the stray finger lands second').toBe(1);
  await pinch(page, fingers, [onCard, onCanvas], [onCard, down]);
  expect(await scale(page), 'the stray finger lands first').toBe(1);
});

test('a double tap on the writing area never zooms the page @req:SPRK-007 @eval:writing-area-never-zooms', async ({ page }) => {
  const { middle, inCanvas } = await openDrawing(page, 'i');
  const fingers = await Fingers.on(page);
  for (const wait of [40, 120, 200]) {
    for (let tap = 0; tap < 2; tap++) {
      await fingers.press(1, middle, inCanvas);
      await fingers.lift(1);
      await page.waitForTimeout(wait);
    }
    await settle(page);
    expect(await scale(page), `${wait} ms between the taps`).toBe(1);
  }
  // Six dots, each once.
  expect((await recordedPath(page)).filter((p) => p.type === 'start').length).toBe(6);
});

test('a page zoomed in until the writing area fills it still draws, and zooms back out @req:SPRK-007 @eval:zoomed-writing-area-lets-go', async ({ page }) => {
  const { canvas, middle, inCard } = await openDrawing(page, 'o');
  const fingers = await Fingers.on(page);
  await pinch(page, fingers, ...spread(middle, inCard));
  const zoomed = await scale(page);
  expect(zoomed).toBeGreaterThan(2);

  // Drag what is above the writing area up until only the writing area is on
  // the screen.
  for (let i = 0; i < 12 && (await onScreen(page)).top < canvas.y; i++) {
    const { top } = await onScreen(page);
    const y = Math.min(canvas.y - 8 - top, 60);
    await fingers.press(1, 40, y);
    for (let step = 1; step <= 8; step++) {
      await fingers.move(1, 40, y - step * 10);
      await page.waitForTimeout(16);
    }
    await fingers.lift(1);
    await settle(page);
  }
  const view = await onScreen(page);
  expect(view.top).toBeGreaterThanOrEqual(canvas.y);
  expect(view.top + view.height).toBeLessThanOrEqual(canvas.y + canvas.height);
  expect(await recordedPath(page)).toEqual([]);

  // One finger draws where it touches and moves nothing, and a tap is one dot.
  const left = view.width * 0.3;
  const y = view.height / 2;
  await fingers.press(1, left, y);
  for (let step = 1; step <= 4; step++) await fingers.move(1, left + step * 8, y);
  await fingers.lift(1);
  await fingers.press(1, left, y + 20);
  await fingers.lift(1);
  await settle(page);
  expect(await onScreen(page)).toEqual(view);
  const drawn = await recordedPath(page);
  expect(drawn.map((p) => p.type ?? 'move')).toEqual(['start', 'move', 'move', 'move', 'move', 'end', 'start', 'end']);
  expect(drawn[0].x).toBeCloseTo(view.left + left - canvas.x, 0);
  expect(drawn[0].y).toBeCloseTo(view.top + y - canvas.y, 0);

  // Two fingers zoom back out, and leave no ink.
  await zoomBackOut(page, fingers);
  expect(await recordedPath(page)).toEqual(drawn);

  // At normal size again, the writing area zooms nothing.
  await pinch(page, fingers, ...spread(middle, canvas.y + canvas.height / 2));
  expect(await scale(page)).toBe(1);
});
