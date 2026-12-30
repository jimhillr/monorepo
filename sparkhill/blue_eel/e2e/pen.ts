import type { Page } from '@playwright/test';

/**
 * How a tablet tells the page about its pen: Safari marks the touch itself
 * (`Touch.touchType`), Chromium on Android sends a pointer event marked
 * `pen` just before a touch that looks like any other.
 */
export type Tablet = 'iPad' | 'Android';

/**
 * A pen for tests, on the canvas. Chromium DevTools can't send a pen's
 * touches, so these events are made up in the page; the fingers and palms
 * beside it are the real touches of touch.ts. Only a real tablet shows that
 * its pen sends the same ones
 * (standards/docs/runbooks/try-blue-eel-with-a-pen.md).
 */
export class Pen {
  constructor(private page: Page, private tablet: Tablet) {}

  /** Puts the pen down at page point (x, y). */
  press(x: number, y: number): Promise<void> {
    return this.send('pointerdown', 'touchstart', x, y);
  }

  /** Moves the pen, which is down, to page point (x, y). */
  move(x: number, y: number): Promise<void> {
    return this.send('pointermove', 'touchmove', x, y);
  }

  /** Lifts the pen at page point (x, y). */
  lift(x: number, y: number): Promise<void> {
    return this.send('pointerup', 'touchend', x, y);
  }

  private send(pointer: string, type: string, x: number, y: number): Promise<void> {
    return this.page.evaluate(
      ({ tablet, pointer, type, x, y }) => {
        const target = document.getElementById('eel-canvas')!;
        const how = { bubbles: true, cancelable: true };
        const touch = new Touch({ identifier: 900, target, clientX: x, clientY: y });
        if (tablet === 'iPad') Object.defineProperty(touch, 'touchType', { value: 'stylus' });
        else target.dispatchEvent(new PointerEvent(pointer, { ...how, pointerId: 900, pointerType: 'pen', clientX: x, clientY: y }));
        target.dispatchEvent(new TouchEvent(type, { ...how, changedTouches: [touch] }));
      },
      { tablet: this.tablet, pointer, type, x, y },
    );
  }
}
