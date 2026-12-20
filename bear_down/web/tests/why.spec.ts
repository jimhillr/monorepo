import { test, expect } from './app';

/**
 * "Why it matters" is one closed row on every card (decision 0021, part 3)
 * that still looks like something to tap: a chevron that turns when it
 * opens, and a count a fan would say. It opens to the reasons and the
 * disagree button.
 */
test.describe('Why it matters', () => {
  test('shows a chevron that turns when the explanation opens', async ({ page }) => {
    await page.route('**/jimhillr-telemetry.*/event', (route) =>
      route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
    );
    // Before the week's kickoffs, so the picks are in the list.
    await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
    await page.goto('/?arm=a');
    const card = page.locator('ol.picks li.game').nth(2);
    const details = card.locator('details.why-disclosure');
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
    await expect(details.locator('ul.why li').first()).toBeVisible();
    await expect(card.getByRole('button', { name: 'Disagree? Tell us why' })).toBeVisible();
    await expect.poll(async () => (await chevron()).transform).not.toBe(closed.transform);
  });
});
