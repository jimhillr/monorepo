import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';

// BEAR-020 (decision 0018): this week's injury reports are their own static
// page, written at build time by `bear_down injuries` from nflverse, so the
// guide only links to it, opened on the chosen team's game. The dev server
// doesn't build that page, so the page itself is checked on the live site
// after each deploy (@smoke) and by the CLI's own tests. The menu's link
// is a Rust test of the screen (`src/screens.rs`).
test.describe('injuries', () => {
  test('shows each game, its source and date, and links nothing off the site', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    await page.goto('/injuries#chi');
    await expect(page.locator('h1')).toContainText('injury reports');
    // In season the page has the teams' reports and says where they come
    // from; out of season it says the season is over.
    const source = page.locator('p.source');
    if (await source.count()) {
      await expect(source).toContainText('from nflverse (CC-BY-4.0)');
      await expect(source).toContainText('this page was built');
      await expect(page.locator('#chi')).toHaveCount(1);
      await expect(page.getByRole('heading', { name: 'Reading a report' })).toBeVisible();
    } else {
      await expect(page.locator('main')).toContainText('season is over');
    }
    await expect(page.locator('a[href^="http"]')).toHaveCount(0);
    await expect(page.locator('img')).toHaveCount(0);
    await expect(page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Picks' })).toHaveAttribute('href', '/');
  });

  // The page takes a newer report than its own from the live Worker
  // (live/src/injuries.rs), so a final report shows without a deploy. The
  // markup is what `bear_down injuries` writes (cli/src/injuries_page.rs,
  // whose tests pin it), with the real public/newer.js from disk.
  const script = readFileSync(join(__dirname, '..', 'public', 'newer.js'), 'utf8');
  const report = (status: string) => `<h1>Week 16 NFL injury reports</h1>
<details class="report-game"><summary><h2>Packers at Bears</h2></summary>
<div class="report-body"><span id="gb"></span><span id="chi"></span><table><tr><th scope="row">Colston Loveland (TE)</th><td>${status}</td></tr></table></div></details>
`;
  const built = `<!DOCTYPE html><html lang="en-US"><head><meta charset="utf-8"><title>Week 16 NFL injury reports · Bear Down</title></head>
<body class="static-page"><main>
${report('Not known yet')}<script src="/newer.js" data-from="/api/injuries" data-built-at="2026-12-24T16:15:00Z" defer></script>
</main></body></html>`;
  const fresh = (built_at: string) => ({ built_at, updated_at: '2026-12-25T07:01:00Z', title: 'Week 16 NFL injury reports', body: report('Questionable') });

  for (const [label, answer, shown] of [
    ['a report read since the build shows', { json: fresh('2026-12-25T07:15:09Z') }, 'Questionable'],
    ['one read before the build does not', { json: fresh('2026-12-24T07:15:09Z') }, 'Not known yet'],
    ['with none kept, the built page stays', { status: 204 }, 'Not known yet'],
    ['with the Worker down, the built page stays', { status: 500, body: 'no' }, 'Not known yet'],
  ] as const) {
    test(`each morning's report without a deploy: ${label}`, async ({ page }) => {
      await page.route('**/injuries', (route) => route.fulfill({ contentType: 'text/html', body: built }));
      await page.route('**/newer.js', (route) => route.fulfill({ contentType: 'text/javascript', body: script }));
      let answered = () => {};
      const asked = new Promise<void>((resolve) => (answered = resolve));
      let hold = () => {};
      const opened = new Promise<void>((resolve) => (hold = resolve));
      await page.route('**/api/injuries', async (route) => {
        await opened;
        await route.fulfill(answer);
        answered();
      });
      await page.goto('/injuries');
      // Opened before the answer comes, the game stays open after it.
      await page.locator('details').evaluate((game: HTMLDetailsElement) => (game.open = true));
      hold();
      await asked;
      await expect(page.locator('td')).toHaveText(shown);
      await expect(page.locator('td')).toBeVisible();
      await expect(page).toHaveTitle('Week 16 NFL injury reports · Bear Down');
    });
  }
});
