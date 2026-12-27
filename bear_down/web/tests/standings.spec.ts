import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';

// BEAR-019 (decision 0018): the full standings are their own static page,
// written at build time by `bear_down standings`, so the menu only links
// to it and its first paint doesn't grow. The dev server doesn't build that
// page, so the page itself is checked on the live site after each deploy
// (@smoke) and by the CLI's own tests. The menu's link is a Rust test of
// the screen (`src/screens.rs`).
test.describe('standings', () => {
  test('shows every division, both seedings, its source and the marks', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    await page.goto('/standings');
    await expect(page.locator('h1')).toContainText('NFL standings');
    for (const conference of ['AFC', 'NFC']) {
      await expect(page.getByRole('heading', { name: `${conference} playoff seeding` })).toBeVisible();
      for (const region of ['East', 'North', 'South', 'West']) {
        await expect(page.getByRole('heading', { name: `${conference} ${region}`, exact: true })).toBeVisible();
      }
    }
    await expect(page.locator('p.source', { hasText: 'built' })).toContainText(/nflverse (results through|schedule)/);
    await expect(page.getByRole('heading', { name: 'What marks mean' })).toBeVisible();
    await expect(page.locator('a[href^="http"]')).toHaveCount(0);
    // The same menu as the guide (decision 0021), with this page marked.
    await expect(page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Picks' })).toHaveAttribute('href', '/');
    await expect(page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Standings' })).toHaveAttribute('aria-current', 'page');
  });

  // Rule 1 of decision 0018: the page flags itself once the next game's
  // final should be on it (kickoff plus about four hours). The note is in
  // the page from the build, hidden, and /stale.js (public/, same origin)
  // shows it when the clock passes data-stale-after. The dev server has no
  // /standings, so this serves the markup `bear_down standings` writes
  // (cli/src/standings.rs, `behind_note`, whose tests pin it) and the real
  // public/stale.js, read from disk: on CI's dev server /stale.js didn't
  // answer with the script, so the test serves both itself.
  const staleAfter = '2026-12-20T22:00:00Z';
  const standings = `<!DOCTYPE html><html lang="en-US"><head><meta charset="utf-8"><title>NFL standings · Bear Down</title></head>
<body class="static-page"><main><h1>2026 NFL standings</h1>
<p class="source">Results through the games of Dec 15. Worked out by Bear Down from the nflverse schedule and results, built Wed, Dec 16 · 4:00 AM ET. The next game kicks off Sun, Dec 20 · 1:00 PM ET; within about an hour of its final, this page has it. If it doesn't by then, the page is behind.</p>
<p class="behind" data-stale-after="${staleAfter}" hidden><strong>Not updated since Wed, Dec 16 · 4:00 AM ET.</strong> The game that kicked off Sun, Dec 20 · 1:00 PM ET should be here by now, so these standings may be missing its result.</p>
<script src="/stale.js" defer></script>
</main></body></html>`;
  const staleJs = readFileSync(join(__dirname, '..', 'public', 'stale.js'), 'utf8');
  const note = (page: import('@playwright/test').Page) => page.getByText('Not updated since Wed, Dec 16 · 4:00 AM ET.');

  for (const [label, at, shown] of [
    ['before the time the page is current, so no note', '2026-12-20T21:59:00Z', false],
    ['past kickoff plus four hours with no new build, the note shows', '2026-12-20T22:01:00Z', true],
  ] as const) {
    test(`says it is behind once the next final is due: ${label}`, async ({ page }) => {
      await page.route('**/standings', (route) => route.fulfill({ contentType: 'text/html', body: standings }));
      await page.route('**/stale.js', (route) => route.fulfill({ contentType: 'text/javascript', body: staleJs }));
      await page.clock.setFixedTime(new Date(at));
      const script = page.waitForResponse('**/stale.js');
      await page.goto('/standings');
      await script;
      await expect(page.locator('h1')).toHaveText('2026 NFL standings');
      // What the page sees, so a failure says whether the clock or the script is off.
      const seen = await page.evaluate(() => ({ now: new Date(Date.now()).toISOString(), after: document.querySelector('[data-stale-after]')?.getAttribute('data-stale-after') }));
      if (shown) {
        await expect(note(page), JSON.stringify(seen)).toBeVisible();
      } else {
        await expect(page.locator('p.behind'), JSON.stringify(seen)).toBeHidden();
      }
    });
  }

  // The page takes standings newer than its own from the live Worker
  // (live/src/standings.rs), so a final shows without a deploy.
  const newerJs = readFileSync(join(__dirname, '..', 'public', 'newer.js'), 'utf8');
  const built = standings.replace('</main>', '<script src="/newer.js" data-from="/api/standings" data-built-at="2026-12-16T09:00:00Z" defer></script>\n</main>');
  const fresh = (built_at: string) => ({
    built_at,
    title: '2026 NFL standings',
    body: `<h1>2026 NFL standings</h1>
<table><tr><th scope="row">Chicago Bears</th><td>12-3</td></tr></table>
<p class="behind" data-stale-after="2026-12-21T05:20:00Z" hidden><strong>Not updated since Sun, Dec 20 · 4:20 PM ET.</strong></p>
`,
  });

  for (const [label, answer, record, behind] of [
    ['newer ones show, with their own note', { json: fresh('2026-12-20T21:20:00Z') }, 1, 'Dec 20 · 4:20 PM ET'],
    ['ones from before the build do not', { json: fresh('2026-12-15T21:20:00Z') }, 0, 'Dec 16 · 4:00 AM ET'],
    ['with none kept, the built page stays', { status: 204 }, 0, 'Dec 16 · 4:00 AM ET'],
    ['with the Worker down, the built page stays', { status: 500, body: 'no' }, 0, 'Dec 16 · 4:00 AM ET'],
  ] as const) {
    test(`a final shows without a deploy: ${label}`, async ({ page }) => {
      await page.route('**/standings', (route) => route.fulfill({ contentType: 'text/html', body: built }));
      await page.route('**/stale.js', (route) => route.fulfill({ contentType: 'text/javascript', body: staleJs }));
      await page.route('**/newer.js', (route) => route.fulfill({ contentType: 'text/javascript', body: newerJs }));
      await page.route('**/api/standings', (route) => route.fulfill(answer));
      // Past both notes' times, so the one on the page shows.
      await page.clock.setFixedTime(new Date('2026-12-21T12:00:00Z'));
      const asked = page.waitForResponse('**/api/standings');
      await page.goto('/standings');
      await asked;
      await expect(page.locator('p.behind')).toContainText(behind);
      await expect(page.locator('p.behind')).toBeVisible();
      await expect(page.getByRole('cell', { name: '12-3' })).toHaveCount(record);
    });
  }

  test('no final over a day old is missing from the live standings and results', { tag: '@smoke' }, async ({ request }) => {
    test.skip(!process.env.BASE_URL, 'the files are written at build time; the dev server has none');
    // As built, before the page takes anything newer from the live Worker.
    const html = await (await request.get('/standings')).text();
    // The earliest game with no result, four hours after its kickoff.
    const due = html.match(/data-stale-after="([^"]+)"/)?.[1];
    if (due) {
      expect(Date.now(), `a game due by ${due} has no result`).toBeLessThan(Date.parse(due) + 24 * 3_600_000);
    }
    // results.json has the same finals: each is on two teams' records.
    const records = [...html.matchAll(/<tr><td>[^<]*<\/td><th scope="row">[^<]*<\/th><td>(\d+)-(\d+)(?:-(\d+))?<\/td>/g)];
    expect(records).toHaveLength(32);
    const played = records.reduce((sum, [, ...counts]) => sum + counts.reduce((n, count) => n + Number(count ?? 0), 0), 0);
    const results = await (await request.get('/results.json')).json();
    expect(results.games).toHaveLength(played / 2);
  });

  test('flags itself on the live site once its next final is due', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the page is written at build time; the dev server has none');
    // A day after the site's own data-stale-after time, the live page says it is behind.
    await page.goto('/standings');
    const behind = page.locator('p.behind[data-stale-after]');
    test.skip(!(await behind.count()), 'no next game this season, so nothing to be behind on');
    const after = await behind.getAttribute('data-stale-after');
    await page.clock.setFixedTime(new Date(Date.parse(after ?? '') + 24 * 3_600_000));
    await page.reload();
    await expect(behind).toBeVisible();
    await expect(behind).toContainText('Not updated since');
  });
});
