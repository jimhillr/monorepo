import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';

// BEAR-021 and BEAR-027: the stats and matchups pages take newer content
// than they were built with from the live Worker (live/src/pages.rs), so a
// game shows without a deploy. The dev server has neither page, so this
// serves the markup `bear_down stats` and `bear_down matchups` write (the
// CLI's tests pin it) with the real newer.js and stale.js from disk.
const file = (name: string) => readFileSync(join(__dirname, '..', 'public', name), 'utf8');

type Page = import('@playwright/test').Page;

const serve = async (page: Page, path: string, main: string, answer: object) => {
  const html = `<!DOCTYPE html><html lang="en-US"><head><meta charset="utf-8"><title>Built · Bear Down</title></head>
<body class="static-page"><main>${main}<script src="/stale.js" defer></script>
<script src="/newer.js" data-from="/api${path}" data-built-at="2026-12-27T09:00:00Z" defer></script>
</main></body></html>`;
  await page.route(`**${path}`, (route) => route.fulfill({ contentType: 'text/html', body: html }));
  for (const script of ['newer.js', 'stale.js']) {
    await page.route(`**/${script}`, (route) => route.fulfill({ contentType: 'text/javascript', body: file(script) }));
  }
  await page.route(`**/api${path}`, (route) => route.fulfill(answer));
  await page.clock.setFixedTime(new Date('2026-12-28T12:00:00Z'));
};

test.describe('pages between deploys', () => {
  const bar = (week: number) => `<nav class="week-bar" aria-label="Week"><select><option data-week="2026-${week}" selected>Week ${week} (now)</option></select></nav>`;
  const stats = (week: number) => `<h1>Chicago Bears stats, 2026</h1>\n<p class="source">Through week ${week}. Stats from nflverse (CC-BY-4.0).</p>\n`;

  for (const [label, answer, week] of [
    ['newer ones show', { json: { built_at: '2026-12-28T07:15:20Z', title: 'Chicago Bears stats, 2026', body: stats(16) + bar(17) } }, 16],
    ['with the Worker down, the built page stays', { status: 500, body: 'no' }, 15],
  ] as const) {
    test(`a game's stats show the morning after: ${label}`, async ({ page }) => {
      await serve(page, '/stats/CHI', bar(16) + stats(15), answer);
      const asked = page.waitForResponse('**/api/stats/CHI');
      await page.goto('/stats/CHI');
      await asked;
      await expect(page.locator('p.source')).toContainText(`Through week ${week}.`);
      // The week bar stays on top, and there is one.
      await expect(page.locator('main > :first-child')).toHaveClass('week-bar');
      await expect(page.locator('.week-bar')).toContainText(`Week ${week + 1} (now)`);
    });
  }

  test('a final shows on matchups, and the team being read stays open', async ({ page }) => {
    const matchups = (after: string, words: string) => `<h1>Who can the Bears meet in the playoffs?</h1>
<p class="behind" data-stale-after="${after}" hidden><strong>Not updated since.</strong></p>
<details class="report-game" id="sea"><summary>Seattle Seahawks</summary><p>${words}</p></details>
<details class="report-game" id="kc"><summary>Kansas City Chiefs</summary><p>Super Bowl</p></details>`;
    let answer = () => {};
    const held = new Promise<void>((resolve) => { answer = resolve; });
    await serve(page, '/matchups/CHI', matchups('2026-12-27T22:00:00Z', 'Before the final'), {});
    await page.route('**/api/matchups/CHI', async (route) => {
      await held;
      await route.fulfill({
        json: {
          built_at: '2026-12-27T21:20:00Z',
          title: 'Who can the Bears meet in the playoffs?',
          body: matchups('2026-12-29T05:15:00Z', 'After the final'),
        },
      });
    });
    await page.goto('/matchups/CHI');
    // The built page is past its time, so it says it is behind until the
    // newer one comes.
    await expect(page.locator('p.behind')).toBeVisible();
    await page.evaluate(() => { (document.getElementById('sea') as HTMLDetailsElement).open = true; });
    answer();
    await expect(page.getByText('After the final')).toBeVisible();
    await expect(page.locator('p.behind')).toBeHidden();
    await expect(page.getByText('Super Bowl')).toBeHidden();
  });
});
