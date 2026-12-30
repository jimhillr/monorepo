import AxeBuilder from '@axe-core/playwright';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { test, expect, stubFans, type Page } from './app';

/**
 * BEAR-030: a team's biggest threats in one list, on a page of its own.
 * The deploy writes each team's rows (`bear_down threats --site`,
 * `/threats/<team>.json`); the dev server has none, so these serve the
 * Bears' rows before week 12 of 2026, the sample guide's week. What the
 * list says for a file is checked without a browser (`src/screens/threats.rs`);
 * here are the fetch, the layout on a phone, axe and the one send.
 */
const threats = readFileSync(join(__dirname, 'fixtures', 'threats-chi.json'), 'utf8');
const DISAGREE = 'Disagree? Tell us why';
const WHICH = 'Which rival is too high or too low, and why?';

async function serveThreats(page: Page, body = threats) {
  await page.route('**/threats/CHI.json', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body }),
  );
}

test.describe('Biggest threats', { tag: '@req:BEAR-030' }, () => {
  test('the menu opens one list, biggest threat first, that says it is an estimate', async ({ page }) => {
    await serveThreats(page);
    await page.goto('/?arm=a');
    await page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Threats' }).click();
    await expect(page).toHaveURL(/\/threats\?arm=a$/);
    await expect(page).toHaveTitle('Threats: Bear Down');
    const list = page.locator('section.threats');
    await expect(list.getByRole('heading', { level: 2 })).toHaveText("The Bears' biggest threats");
    await expect(list.getByRole('note')).toContainText('An estimate, not a proof');
    const rows = list.locator('li.threat');
    await expect(rows).toHaveCount(7);
    expect(await rows.evaluateAll((all) => all.map((row) => row.getAttribute('data-rival')))).toEqual(
      ['SF', 'DET', 'MIN', 'GB', 'LA', 'SEA', 'NYG'],
    );
    // The numbers behind a row are one tap away.
    const vikings = rows.nth(2);
    await expect(vikings.locator('.threat-numbers')).toBeHidden();
    await vikings.locator('summary').click();
    await expect(vikings.locator('.threat-numbers')).toBeVisible();
    await expect(vikings.locator('.threat-more p')).toContainText("points of the Bears' title chance");
    // No link leaves the site, and nothing names a betting line.
    expect(await list.locator('a[href^="http"]').count()).toBe(0);
    await expect(list).not.toContainText(/betting/i);
    const axe = await new AxeBuilder({ page }).include('section.threats').withTags(['wcag2a', 'wcag2aa']).analyze();
    expect(axe.violations).toEqual([]);
  });

  test('fits a phone, with every row a 44 px target and the bar between the name and the total', async ({ page }) => {
    await page.setViewportSize({ width: 320, height: 640 });
    await serveThreats(page);
    await page.goto('/threats');
    const rows = page.locator('section.threats li.threat');
    await expect(rows.first()).toBeVisible();
    expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
    for (const row of await rows.all()) {
      const [name, bar, total, summary] = await Promise.all(
        ['.threat-name', '.threat-bar', '.threat-total', 'summary'].map((part) => row.locator(part).first().boundingBox()),
      );
      expect(summary!.height).toBeGreaterThanOrEqual(44);
      expect(bar!.x).toBeGreaterThanOrEqual(name!.x + name!.width);
      expect(total!.x).toBeGreaterThanOrEqual(bar!.x + bar!.width);
      expect(bar!.width).toBeGreaterThan(40);
    }
    // The biggest row's bar is full, in the colors the key names.
    const first = rows.first().locator('.threat-bar rect').first();
    const seed = await first.evaluate((rect) => getComputedStyle(rect).fill);
    const key = await page.locator('.threat-key .threat-seed').evaluate((item) => getComputedStyle(item, '::before').backgroundColor);
    expect(seed).toBe(key);
  });

  test('a fan who disagrees sends the team, the week, the order shown and their words, only on Send', async ({ page, baseURL }) => {
    await stubFans(page);
    await serveThreats(page);
    await page.goto('/threats');
    const list = page.locator('section.threats');
    const posts: { url: string; body: string | null }[] = [];
    page.on('request', (request) => {
      if (request.method() === 'POST') posts.push({ url: request.url(), body: request.postData() });
    });
    await expect(list.getByRole('group', { name: "Feedback on the Bears' threats" })).toBeVisible();
    await list.getByRole('button', { name: DISAGREE }).click();
    await expect(list.locator('.disagree-shown')).toHaveText("You disagree with the order of the Bears' threats.");
    await expect(list.getByRole('radio')).toHaveCount(0);
    const send = list.getByRole('button', { name: 'Send', exact: true });
    await expect(send).toBeDisabled();
    await list.getByLabel(WHICH).fill('The Vikings are too low');
    const preview = await list.locator('pre.feedback-body').textContent();
    expect(posts).toHaveLength(0);
    await send.click();
    await expect(list.getByRole('status').filter({ hasText: 'Thank you. Your feedback was sent.' })).toBeVisible();
    expect(posts.filter((post) => post.url.endsWith('/api/feedback'))).toEqual([
      { url: new URL('/api/feedback', baseURL).href, body: preview },
    ]);
    const body = JSON.parse(preview ?? '');
    expect(Object.keys(body).sort()).toEqual(['about', 'build', 'note', 'page', 'product', 'topic']);
    expect(body).toMatchObject({
      product: 'bear-down', page: '/threats', topic: 'threats', note: 'The Vikings are too low',
      about: { item: 'CHI.2026_12.threats', shown: 'SF-DET-MIN-GB-LA-SEA-NYG' },
    });
    expect(body.about.variant).toBeUndefined();
  });

  test('a list that is not open says when it opens, and a missing file says so', async ({ page }) => {
    const early = JSON.stringify({ schema: 'bear-down-threats/1', team: 'CHI', built_at: '2026-10-01T12:00:00Z', state: 'early', opens_after_week: 12 });
    await serveThreats(page, early);
    await page.goto('/threats');
    const list = page.locator('section.threats');
    await expect(list.locator('.status')).toContainText('The list opens after week 12.');
    await expect(list.locator('li.threat')).toHaveCount(0);
    await expect(list.getByRole('button', { name: DISAGREE })).toHaveCount(0);
    await page.unroute('**/threats/CHI.json');
    await page.route('**/threats/CHI.json', (route) => route.fulfill({ status: 404, body: '' }));
    await page.reload();
    await expect(list.locator('.status.error')).toContainText("The list couldn't be loaded.");
  });

  test('the live page lists the fan\'s team\'s rivals or says when it opens', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the files are written at build time; the dev server has none');
    for (const [path, heading] of [['/threats', "The Bears' biggest threats"], ['/threats?team=DET', "The Lions' biggest threats"]]) {
      await page.goto(path);
      const list = page.locator('section.threats');
      await expect(list.getByRole('heading', { level: 2 })).toHaveText(heading);
      await expect(list.locator('.status.error')).toHaveCount(0);
      // Rows under the estimate words, or one line that says why there are none.
      const rows = await list.locator('li.threat').count();
      if (rows > 0) await expect(list.getByRole('note')).toContainText('An estimate, not a proof');
      else await expect(list.locator('.status')).toBeVisible();
    }
  });
});
