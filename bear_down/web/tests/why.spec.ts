import { test, expect } from '@playwright/test';

/**
 * The collapsed "Why it matters" on lower games still looks like something
 * to tap: a chevron that turns when it opens, and a count a fan would say.
 */
test.describe('Why it matters', () => {
  test('shows a chevron that turns when the explanation opens', async ({ page }) => {
    await page.route('**/jimhillr-telemetry.*/event', (route) =>
      route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
    );
    await page.goto('/?arm=a');
    const details = page.locator('li.game').nth(2).locator('details.why-disclosure');
    await expect(details).toHaveJSProperty('open', false);

    const summary = details.locator('summary');
    await expect(summary).toHaveText(/^Why it matters: \d+ reasons?$/);

    const chevron = () =>
      summary.evaluate((el) => {
        const style = getComputedStyle(el, '::before');
        return { content: style.content, transform: style.transform };
      });
    const closed = await chevron();
    expect(closed.content).toBe('""');
    expect(closed.transform).not.toBe('none');

    await summary.click();
    await expect(details).toHaveJSProperty('open', true);
    await expect.poll(async () => (await chevron()).transform).not.toBe(closed.transform);
  });
});
