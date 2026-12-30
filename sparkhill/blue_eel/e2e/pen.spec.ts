import { expect, test, type Page } from './csp';
import { Pen, type Tablet } from './pen';
import { saveSettings } from './settings-panel';
import { Fingers } from './touch';

/**
 * Tracing with a tablet's pen (SPRK-007, sparkhill decision 0009 item 5):
 * the pen draws, and a hand resting beside it never does.
 */

test.skip(({ hasTouch }) => !hasTouch, 'needs a touch screen (the phone-size project)');
test.skip(({ browserName }) => browserName !== 'chromium', 'touches go through Chromium DevTools (e2e/touch.ts)');

type Point = { x: number; y: number; type?: string };

const PALM = 2;

const recordedPath = (page: Page) =>
  page.evaluate(() => (window as any).eelCanvas.recordedPath() as Point[]);

const kinds = async (page: Page) => (await recordedPath(page)).map((p) => p.type ?? 'move');

/** Opens practice of `sequence`, ready to draw; the page point a part of the way across and down the canvas. */
async function openDrawing(page: Page, sequence: string) {
  await page.goto('/letter');
  await saveSettings(page, { student: 'Ada', sequence });
  await page.getByRole('button', { name: 'Start' }).tap();
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  await expect(page.getByRole('button', { name: 'Done' })).toBeVisible();
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  return { box, at: (fx: number, fy: number) => [box.x + box.width * fx, box.y + box.height * fy] as const };
}

/** One stroke with the pen, left to right at the canvas's middle. */
async function penStroke(pen: Pen, at: (fx: number, fy: number) => readonly [number, number]): Promise<void> {
  await pen.press(...at(0.3, 0.5));
  await pen.move(...at(0.4, 0.5));
  await pen.lift(...at(0.4, 0.5));
}

for (const tablet of ['iPad', 'Android'] as Tablet[]) {
  test(`${tablet}: a letter traced with a pen passes, whatever the hand beside it does @req:SPRK-007 @eval:pen-ignores-the-hand`, async ({ page }) => {
    // An i, so the pen lifts between a stroke and a dot.
    const { box, at } = await openDrawing(page, 'i');
    const fingers = await Fingers.on(page);
    const pen = new Pen(page, tablet);
    const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
    // The palm lands first and slides, which draws until the pen comes.
    await fingers.press(PALM, ...at(0.9, 0.95));
    await fingers.move(PALM, ...at(0.7, 0.95));
    expect(await kinds(page)).toEqual(['start', 'move']);
    let strokes = 0;
    for (const [i, p] of path.entries()) {
      const spot = [box.x + p.x, box.y + p.y] as const;
      if (p.type === 'start') {
        strokes++;
        await pen.press(...spot);
      } else await pen.move(...spot);
      // The palm shifts as the pen draws.
      if (i % 10 === 0) await fingers.move(PALM, ...at(0.7 + (i % 20) / 100, 0.95));
      if (p.type === 'end' || i === path.length - 1) {
        await pen.lift(...spot);
        // Between strokes the hand lifts, and rests again.
        await fingers.lift(PALM);
        await fingers.press(PALM, ...at(0.8, 0.9));
      }
    }
    expect(strokes).toBeGreaterThan(1);
    await fingers.lift(PALM);
    const drawn = await recordedPath(page);
    expect(drawn.filter((p) => p.type === 'start').length).toBe(strokes);
    expect(drawn.filter((p) => p.type === 'end').length).toBe(strokes);
    await page.getByRole('button', { name: 'Done' }).tap();
    await expect(page.getByText('Great job!')).toBeVisible();
  });

  test(`${tablet}: fingers draw again once the pen has been away a while @req:SPRK-007`, async ({ page }) => {
    await page.clock.install();
    const { at } = await openDrawing(page, 'o');
    const fingers = await Fingers.on(page);
    const slide = async () => {
      await fingers.press(1, ...at(0.3, 0.7));
      await fingers.move(1, ...at(0.5, 0.7));
      await fingers.lift(1);
    };
    await penStroke(new Pen(page, tablet), at);
    const stroke = ['start', 'move', 'end'];
    expect(await kinds(page)).toEqual(stroke);
    await slide();
    expect(await kinds(page), 'the pen has just lifted').toEqual(stroke);
    await page.clock.fastForward(11_000);
    await slide();
    expect(await kinds(page), 'the pen is away').toEqual([...stroke, ...stroke]);
  });
}

test('a palm the tablet takes back leaves no mark beside a pen @req:SPRK-007', async ({ page }) => {
  const { at } = await openDrawing(page, 'o');
  const fingers = await Fingers.on(page);
  await fingers.press(PALM, ...at(0.9, 0.9));
  await fingers.move(PALM, ...at(0.7, 0.9));
  // The pen comes near, not yet down, and the tablet cancels the palm.
  await page.evaluate(() => {
    const canvas = document.getElementById('eel-canvas')!;
    canvas.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerType: 'pen' }));
    canvas.addEventListener('touchmove', (e) => {
      const touches = [...e.changedTouches];
      canvas.dispatchEvent(new TouchEvent('touchcancel', { bubbles: true, changedTouches: touches }));
    }, { once: true });
  });
  await fingers.move(PALM, ...at(0.6, 0.9));
  expect(await recordedPath(page)).toEqual([]);
  await fingers.lift(PALM);
  expect(await recordedPath(page)).toEqual([]);
});

test('a pen that draws as a mouse, as on Windows, takes the stroke from a palm @req:SPRK-007', async ({ page }) => {
  const { at } = await openDrawing(page, 'o');
  const fingers = await Fingers.on(page);
  // Real pen input: Chromium turns it into pen pointer events and mouse events.
  const cdp = await page.context().newCDPSession(page);
  const pen = (type: 'mousePressed' | 'mouseMoved' | 'mouseReleased', [x, y]: readonly [number, number]) =>
    cdp.send('Input.dispatchMouseEvent', { type, x, y, button: 'left', buttons: type === 'mouseReleased' ? 0 : 1, clickCount: 1, pointerType: 'pen' });
  await fingers.press(PALM, ...at(0.9, 0.9));
  await fingers.move(PALM, ...at(0.7, 0.9));
  await pen('mousePressed', at(0.3, 0.5));
  await pen('mouseMoved', at(0.4, 0.5));
  await fingers.move(PALM, ...at(0.6, 0.9));
  await pen('mouseReleased', at(0.4, 0.5));
  await fingers.lift(PALM);
  await fingers.press(PALM, ...at(0.8, 0.9));
  await fingers.lift(PALM);
  const drawn = await recordedPath(page);
  expect(drawn.map((p) => p.type ?? 'move')).toEqual(['start', 'move', 'end']);
  const [x] = at(0.3, 0.5);
  expect(drawn[0].x).toBeCloseTo(x - at(0, 0)[0], 0);
});

test('a Chromium pointer event comes just before its touch, at the same place @req:SPRK-007', async ({ page }) => {
  // How canvas.js knows an Android pen's touch, seen on a real touch.
  const { at } = await openDrawing(page, 'o');
  await page.evaluate(() => {
    const seen: [string, number, number][] = ((window as any).seen = []);
    const canvas = document.getElementById('eel-canvas')!;
    canvas.addEventListener('pointerdown', (e) => seen.push(['pointer', e.clientX, e.clientY]));
    canvas.addEventListener('touchstart', (e) => seen.push(['touch', e.changedTouches[0].clientX, e.changedTouches[0].clientY]));
  });
  const fingers = await Fingers.on(page);
  await fingers.press(1, ...at(0.31, 0.47));
  await fingers.lift(1);
  const seen = await page.evaluate(() => (window as any).seen as [string, number, number][]);
  expect(seen.map(([kind]) => kind)).toEqual(['pointer', 'touch']);
  expect(Math.hypot(seen[0][1] - seen[1][1], seen[0][2] - seen[1][2])).toBeLessThan(2);
});
