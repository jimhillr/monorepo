import { expect, test, type Page } from './csp';
import { trace } from './trace';

/**
 * Practice says how each tracing went to someone who can't see the screen
 * well (SPRK-003): the card's line is a status region, on the page from the
 * first paint, so a screen reader says "Try again!" and "Great job!" as they
 * appear, and says the same answer again after a second miss. The main
 * button keeps the keyboard's place from Start to Go.
 */

const EVAL = '@req:SPRK-003 @eval:practice-says-the-result';

/** Every text the status region is given from now on, one for each change. */
async function listen(page: Page): Promise<void> {
  await page.evaluate(() => {
    const region = document.querySelector('.practice-says [role=status]');
    if (!region) throw new Error('the card has no status region');
    const said: string[] = ((window as any).said = []);
    new MutationObserver(() => said.push(region.textContent?.trim() ?? ''))
      .observe(region, { childList: true, characterData: true, subtree: true });
  });
}

const said = (page: Page) => page.evaluate(() => (window as any).said as string[]);
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true });

/** Presses the focused button, which must be `name`, with the keyboard. */
async function press(page: Page, name: string, key = 'Enter'): Promise<void> {
  await expect(button(page, name)).toBeFocused();
  await page.keyboard.press(key);
}

test(`the result is said, every time, and the keyboard keeps its place ${EVAL}`, async ({ page }) => {
  await page.goto('/letter?practice=b,c');
  await expect(page.getByRole('status').filter({ hasText: 'Press Start when you are ready to begin.' })).toBeVisible();
  // Only what the learner presses takes the keyboard's place.
  await expect(button(page, 'Start')).not.toBeFocused();
  await listen(page);

  await button(page, 'Start').focus();
  await press(page, 'Start');
  await press(page, "I'm Ready to Try", 'Space');

  // Two misses in a row, with nothing drawn: the same words, said twice.
  await press(page, 'Done');
  await expect.poll(async () => (await said(page)).filter((s) => s === 'Try again!').length).toBe(1);
  await press(page, 'Done', 'Space');
  await expect.poll(async () => (await said(page)).filter((s) => s === 'Try again!').length).toBe(2);

  // The right letter. A finger or a mouse draws it, and the grown-up's
  // keyboard goes back to Done.
  await trace(page, { again: true, done: false });
  await button(page, 'Done').focus();
  await press(page, 'Done');
  await expect.poll(async () => (await said(page)).at(-1)).toBe('Great job!');
  await press(page, "I'm Ready to Try");
  await expect.poll(async () => (await said(page)).at(-1)).toBe('Begin!');
  await expect(button(page, 'Done')).toBeFocused();
});

test(`finishing a level is said, and the keyboard is on Go ${EVAL}`, async ({ page }) => {
  await page.goto('/letter?practice=b');
  await expect(button(page, 'Start')).toBeVisible();
  await listen(page);
  await button(page, 'Start').click();
  // A lone letter is finished after three right tracings (STABILIZE_COUNT).
  for (const answer of ['Great job!', 'Great job!', 'Amazing!']) {
    await trace(page, { done: false });
    await button(page, 'Done').focus();
    await press(page, 'Done');
    await expect.poll(async () => (await said(page)).at(-1)).toBe(answer);
  }
  await expect(button(page, 'Go')).toBeFocused();
  // The grown-ups' link is beside the line, not part of what is said.
  await expect(page.locator('.practice-says [role=status] a')).toHaveCount(0);
});
