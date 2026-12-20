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

/** The first card, with its one row (why, and the disagree button) opened. */
async function firstGame(page: Page) {
  const game = page.locator('li.game').first();
  await game.locator('details.why-disclosure > summary').click();
  return game;
}

test.describe('Disagree and say why', { tag: '@req:BEAR-010' }, () => {
  test('every game offers to disagree, and nothing is sent by looking', { tag: '@smoke' }, async ({ page }) => {
    const events = await stubTelemetry(page);
    await page.goto('/?arm=a');
    const games = page.locator('li.game');
    await expect(games.first()).toBeVisible();
    const count = await games.count();
    // Each card's one row holds it (decision 0021, part 3), closed at first.
    await expect(page.locator('li.game details.why-disclosure .disagree[role="group"]')).toHaveCount(count);
    await expect(page.locator('li.game details.why-disclosure button.disagree-button')).toHaveCount(count);
    await expect(page.locator('li.game details.why-disclosure[open]')).toHaveCount(0);
    // The old passive votes are gone.
    await expect(page.locator('button', { hasText: 'Confusing' })).toHaveCount(0);
    // The privacy line sits in the form it is about, not under the games.
    await expect(page.locator('.privacy')).toHaveCount(0);
    const game = await firstGame(page);
    await expect(game.getByRole('group', { name: /^Feedback on .+ at .+$/ })).toBeVisible();
    await expect(game.getByRole('button', { name: DISAGREE })).toBeVisible();
    expect(events).toHaveLength(0);
  });

  test('the form names the verdict, says what is sent and sends only on Send', { tag: '@smoke' }, async ({ page }) => {
    const events = await stubTelemetry(page);
    await page.goto('/?arm=a');
    const game = await firstGame(page);
    await game.getByRole('button', { name: DISAGREE }).click();
    // One short line, then a link: the facts live in docs/privacy.toml and the
    // guide's Privacy section (design_system decision 0001, point 9).
    const privacy = game.locator('.privacy');
    await expect(privacy).toHaveText('Feedback is sent only when you tap Send, with no id, and what you write stays private. Privacy');
    await expect(privacy.getByRole('link', { name: 'Privacy' })).toHaveAttribute('href', '/help#privacy');
    await expect(privacy).not.toContainText('bear_down.');
    await expect(page.locator('.privacy')).toHaveCount(1);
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
    await expect(page.locator('li.game').first()).toBeVisible();
    const game = await firstGame(page);
    await expect(page.locator('.votes-off')).toHaveCount(0);
    await game.getByRole('button', { name: DISAGREE }).click();
    await game.getByLabel('Why? What did we get wrong?').fill('Wrong team');
    await game.getByRole('button', { name: 'Send' }).click();
    await expect.poll(() => events.length).toBe(1);
    expect(events[0]).toMatchObject({ vote: 'no', note: 'Wrong team' });
  });
});
