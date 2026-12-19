import { test, expect, type Page } from './app';

/**
 * BEAR-010: a fan who disagrees with a verdict can say why. The telemetry
 * Worker is stubbed, and each test checks what the page would have sent.
 */
async function stubTelemetry(page: Page): Promise<unknown[]> {
  const events: unknown[] = [];
  await page.route('**/jimhillr-telemetry.*/event', async (route) => {
    const event = JSON.parse(route.request().postData() ?? 'null');
    // Exposures are covered in arms.spec.ts; keep only the feedback here.
    if (event?.kind === 'feedback') events.push(event);
    await route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } });
  });
  return events;
}

const DISAGREE = 'Disagree? Tell us why';

test.describe('Disagree and say why', { tag: '@req:BEAR-010' }, () => {
  test('every game offers to disagree, and nothing is sent by looking', { tag: '@smoke' }, async ({ page }) => {
    const events = await stubTelemetry(page);
    await page.goto('/?arm=a');
    const games = page.locator('li.game');
    await expect(games.first()).toBeVisible();
    const count = await games.count();
    await expect(page.getByRole('group', { name: /^Feedback on .+ at .+$/ })).toHaveCount(count);
    await expect(page.getByRole('button', { name: DISAGREE })).toHaveCount(count);
    // The old passive votes are gone.
    await expect(page.getByRole('button', { name: 'Confusing' })).toHaveCount(0);
    // The note says what really happens to a fan's data (risk audit 2026-11-29, finding 2).
    const privacy = page.locator('.privacy');
    for (const fact of [
      'only when you tap Send',
      'jimhillr-telemetry.jim-hill-r.workers.dev',
      'which ranking and page version you saw, with no id',
      'IP address only to limit how fast events arrive and never stores it',
      'kept about 90 days; only counts are published',
      'Cloudflare Web Analytics',
      // Every key the page keeps in the browser (user guide, Privacy).
      'bear_down.star',
      'ds-theme',
      'bear_down.watch_market',
      'bear_down.ab_id',
      'bear_down.seen.',
    ]) {
      await expect(privacy).toContainText(fact);
    }
    expect(events).toHaveLength(0);
  });

  test('the form names the verdict, says what is sent and sends only on Send', { tag: '@smoke' }, async ({ page }) => {
    const events = await stubTelemetry(page);
    await page.goto('/?arm=a');
    const game = page.locator('li.game').first();
    await game.getByRole('button', { name: DISAGREE }).click();
    await expect(game.locator('.disagree-shown')).toContainText(/^You disagree with “.+” for .+ at .+\.$/);
    await expect(game.locator('.disagree-sent')).toContainText('jimhillr-telemetry.jim-hill-r.workers.dev');
    await expect(game.locator('.disagree-sent')).toContainText('No id, no cookie, no tracking');
    const send = game.getByRole('button', { name: 'Send' });
    // A reason first.
    await expect(send).toBeDisabled();

    // Cancel sends nothing.
    await game.getByRole('button', { name: 'Cancel' }).click();
    await expect(game.getByRole('button', { name: DISAGREE })).toBeVisible();

    await game.getByRole('button', { name: DISAGREE }).click();
    await game.getByLabel('Why? What did we get wrong?').fill('Felt like it mattered');
    expect(events).toHaveLength(0);
    await send.click();
    await expect(game.getByText('Thanks for telling us why. It was sent.')).toBeVisible();
    await expect.poll(() => events.length).toBe(1);
    expect(events[0]).toMatchObject({
      kind: 'feedback', project: 'bear_down', arm: 'a', tab: 'super_bowl', vote: 'no', note: 'Felt like it mattered',
    });
  });

  test('Do Not Track still lets a fan disagree on purpose', { tag: '@smoke' }, async ({ page }) => {
    await page.addInitScript(() => {
      Object.defineProperty(navigator, 'doNotTrack', { get: () => '1' });
    });
    const events = await stubTelemetry(page);
    await page.goto('/?arm=a');
    const game = page.locator('li.game').first();
    await expect(game).toBeVisible();
    await expect(page.locator('.votes-off')).toHaveCount(0);
    await game.getByRole('button', { name: DISAGREE }).click();
    await game.getByLabel('Why? What did we get wrong?').fill('Wrong team');
    await game.getByRole('button', { name: 'Send' }).click();
    await expect.poll(() => events.length).toBe(1);
    expect(events[0]).toMatchObject({ vote: 'no', note: 'Wrong team' });
  });
});
