import AxeBuilder from '@axe-core/playwright';
import { test, expect, stubFans, type Page } from './app';

/**
 * BEAR-010: a fan who disagrees with a verdict can say why, in the shared
 * feedback form (`feedback_dioxus`), which sends to Bear Down's own
 * `/api/feedback`. The route is stubbed, and each test checks what the page
 * would have sent (FDBK-001, FDBK-002, FDBK-004 and FDBK-008 in
 * feedback/docs/requirements.md).
 */
const DISAGREE = 'Disagree? Tell us why';
const WHY = 'Why? What did we get wrong?';

/** The `n`th card, with its one row (why, and the disagree button) opened. */
async function openGame(page: Page, n = 0) {
  const game = page.locator('li.game').nth(n);
  await game.locator('details.why-disclosure > summary').click();
  return game;
}

/** Every POST the page makes from now on. */
function recordPosts(page: Page) {
  const posts: { url: string; body: string | null }[] = [];
  page.on('request', (request) => {
    if (request.method() === 'POST') posts.push({ url: request.url(), body: request.postData() });
  });
  return posts;
}

test.describe('Disagree and say why', { tag: '@req:BEAR-010' }, () => {
  test('every game offers to disagree, and nothing is sent by looking', { tag: '@smoke' }, async ({ page }) => {
    const events = await stubFans(page);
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
    const game = await openGame(page);
    await expect(game.getByRole('group', { name: /^Feedback on .+ at .+$/ })).toBeVisible();
    await expect(game.getByRole('button', { name: DISAGREE })).toBeVisible();
    expect(events).toHaveLength(0);
  });

  test('the form names the verdict, shows what is sent and sends exactly that only on Send', { tag: '@smoke' }, async ({ page, baseURL }) => {
    await stubFans(page);
    await page.goto('/?arm=a');
    const game = await openGame(page);
    const posts = recordPosts(page);
    const feedback = () => posts.filter((post) => post.url.endsWith('/api/feedback'));
    await game.getByRole('button', { name: DISAGREE }).click();
    // One short line, then a link: the facts live in docs/privacy.toml and the
    // guide's Privacy section (design_system decision 0001, point 9).
    const privacy = game.locator('.privacy');
    await expect(privacy).toHaveText('Feedback is sent only when you tap Send, with no id, and what you write stays private. Privacy');
    await expect(privacy.getByRole('link', { name: 'Privacy' })).toHaveAttribute('href', '/help#privacy');
    await expect(page.locator('.privacy')).toHaveCount(1);
    await expect(game.locator('.disagree-shown')).toContainText(/^You disagree with “.+” for .+ at .+\.$/);
    // One topic and no rating: the form asks only why.
    await expect(game.getByRole('radio')).toHaveCount(0);
    const send = game.getByRole('button', { name: 'Send', exact: true });
    // A reason first.
    await expect(send).toBeDisabled();

    // Cancel sends nothing.
    await game.getByRole('button', { name: 'Cancel' }).click();
    await expect(game.getByRole('button', { name: DISAGREE })).toBeVisible();

    await game.getByRole('button', { name: DISAGREE }).click();
    await game.getByLabel(WHY).fill('Felt like it mattered, tell me at fan@example.com');
    const preview = await game.locator('pre.feedback-body').textContent();
    expect(feedback()).toHaveLength(0);
    await send.click();
    await expect(game.getByRole('status').filter({ hasText: 'Thank you. Your feedback was sent.' })).toBeVisible();
    // One request, to the page's own origin, whose body is the preview.
    expect(feedback()).toEqual([{ url: new URL('/api/feedback', baseURL).href, body: preview }]);
    const body = JSON.parse(preview ?? '');
    expect(Object.keys(body).sort()).toEqual(['about', 'build', 'note', 'page', 'product', 'topic']);
    expect(body).toMatchObject({
      product: 'bear-down', page: '/', topic: 'verdict', note: 'Felt like it mattered, tell me at [email]',
      about: { item: `CHI.super_bowl.${await game.getAttribute('data-game')}`, variant: 'a' },
    });
    // The note is gone, so a second tap can't send it twice.
    await expect(send).toBeDisabled();
  });

  test('open forms meet WCAG 2.2 AA and fit a 320 px phone', async ({ page }) => {
    await stubFans(page);
    await page.setViewportSize({ width: 320, height: 640 });
    await page.goto('/?arm=a');
    // Two at once: their labels must not share an id.
    for (const n of [0, 1]) {
      const game = await openGame(page, n);
      await game.getByRole('button', { name: DISAGREE }).click();
      await game.getByLabel(WHY).fill(`Reason ${n}`);
      await expect(game.locator('pre.feedback-body')).toContainText(`Reason ${n}`);
    }
    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'])
      .analyze();
    expect(results.violations).toEqual([]);
    expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
    const ids = await page.locator('.disagree [id]').evaluateAll((els) => els.map((el) => el.id));
    expect(new Set(ids).size).toBe(ids.length);
  });

  test('Do Not Track still lets a fan disagree on purpose', { tag: '@smoke' }, async ({ page }) => {
    await page.addInitScript(() => {
      Object.defineProperty(navigator, 'doNotTrack', { get: () => '1' });
    });
    const events = await stubFans(page);
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();
    const game = await openGame(page);
    await game.getByRole('button', { name: DISAGREE }).click();
    await game.getByLabel(WHY).fill('Wrong team');
    await game.getByRole('button', { name: 'Send', exact: true }).click();
    await expect.poll(() => events.length).toBe(1);
    expect(events[0]).toMatchObject({ kind: 'feedback', note: 'Wrong team' });
  });
});
