import type { Page } from '@playwright/test';

/** Doubles the browser's own text size (a person's setting, 16 px unless
 * they change it), for the pages opened after it. */
export async function doubleTheText(page: Page): Promise<void> {
  const devtools = await page.context().newCDPSession(page);
  await devtools.send('Page.setFontSizes', { fontSizes: { standard: 32 } });
}

/** What of the header at `selectors` sticks out of it or off the screen,
 * and whether the page scrolls sideways. */
export async function spills(page: Page, selectors: string[]): Promise<string[]> {
  return page.evaluate((selectors) => {
    const header = document.querySelector('#main .app-header')!.getBoundingClientRect();
    const found = selectors.flatMap((selector) => {
      const box = document.querySelector(`#main ${selector}`)!.getBoundingClientRect();
      const inside = box.top >= header.top && box.bottom <= header.bottom && box.left >= 0 && box.right <= window.innerWidth;
      return inside ? [] : [`${selector} ${JSON.stringify(box)} in ${JSON.stringify(header)}`];
    });
    const doc = document.scrollingElement!;
    if (doc.scrollWidth > window.innerWidth) found.push(`the page is ${doc.scrollWidth} px wide`);
    return found;
  }, selectors);
}
