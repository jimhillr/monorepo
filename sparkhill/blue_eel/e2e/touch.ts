import type { CDPSession, Page } from '@playwright/test';

type Point = { x: number; y: number; type?: string };

/**
 * A touch screen for tests: real touch input, one or more fingers at once
 * (E2E-004, standards decision 0053). `page.mouse` never fires
 * `touchstart`, so the canvas's touch path is only tested through this.
 *
 * In Chromium it sends touches through a DevTools session's
 * `Input.dispatchTouchEvent`, which the browser turns into the same touch
 * events a finger makes. A press or move lists every finger that is down;
 * a lift lists only the finger that lifts.
 * Other browsers have no such session; WebKit gets its own way in when the
 * shared Playwright config brings WebKit to Blue Eel
 * (standards/issues/shared-playwright-config-and-matrix.md).
 */
export class Fingers {
  private down = new Map<number, { x: number; y: number; radius: number }>();

  private constructor(private cdp: CDPSession) {}

  static async on(page: Page): Promise<Fingers> {
    if (page.context().browser()?.browserType().name() !== 'chromium') {
      throw new Error('Fingers sends touches through Chromium DevTools; this browser has none');
    }
    return new Fingers(await page.context().newCDPSession(page));
  }

  /**
   * Puts finger `id` down at page point (x, y). `radius` is the touch's
   * size in CSS px, as the browser reports it in `Touch.radiusX` and
   * `radiusY`: a fingertip's is small, a palm's large.
   */
  async press(id: number, x: number, y: number, radius = 4): Promise<void> {
    this.down.set(id, { x, y, radius });
    await this.send('touchStart');
  }

  /** Moves finger `id`, which is down, to page point (x, y). */
  async move(id: number, x: number, y: number): Promise<void> {
    const at = this.down.get(id);
    if (!at) throw new Error(`finger ${id} is not down`);
    this.down.set(id, { ...at, x, y });
    await this.send('touchMove');
  }

  /** Lifts finger `id`. */
  async lift(id: number): Promise<void> {
    const at = this.down.get(id);
    if (!at) throw new Error(`finger ${id} is not down`);
    this.down.delete(id);
    // A touchEnd lifts the fingers it lists, and only those.
    await this.cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [{ id, x: at.x, y: at.y }] });
  }

  private async send(type: 'touchStart' | 'touchMove'): Promise<void> {
    const touchPoints = [...this.down].map(([id, p]) => ({ id, x: p.x, y: p.y, radiusX: p.radius, radiusY: p.radius, force: 1 }));
    await this.cdp.send('Input.dispatchTouchEvent', { type, touchPoints });
  }
}

/** The finger that draws, in every test. */
export const PEN = 1;

/**
 * Traces the letter on show along its demonstration with one finger, as
 * `trace` in trace.ts does with the mouse, then presses ✓. `between`, if
 * given, runs after each stroke's first point, with the finger still down,
 * so a test can rest a second finger on the screen or check the page.
 * `ready`, if given, runs once the demonstration has ended, before the
 * first stroke, so a test can rest a palm on the canvas first.
 */
export async function traceByTouch(
  page: Page,
  fingers: Fingers,
  {
    done = true,
    between,
    ready,
  }: { done?: boolean; between?: (stroke: number) => Promise<void>; ready?: () => Promise<void> } = {},
): Promise<void> {
  await page.getByRole('button', { name: "I'm Ready to Try" }).tap();
  if (ready) await ready();
  const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
  const box = await page.locator('#eel-canvas').boundingBox();
  if (!box) throw new Error('the canvas is not on the page');
  const strokes: Point[][] = [];
  for (const p of path) {
    if (p.type === 'start' || strokes.length === 0) strokes.push([]);
    strokes[strokes.length - 1].push(p);
  }
  for (const [i, stroke] of strokes.entries()) {
    await fingers.press(PEN, box.x + stroke[0].x, box.y + stroke[0].y);
    if (between) await between(i);
    for (const p of stroke.slice(1)) await fingers.move(PEN, box.x + p.x, box.y + p.y);
    await fingers.lift(PEN);
  }
  if (done) await page.getByRole('button', { name: 'Done' }).tap();
}
