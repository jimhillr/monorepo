import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { expect, test, type Page } from '@playwright/test';

/**
 * BEAR-025 on Standings, Injuries and Stats: a static page for each week,
 * with the app's week bar on top. The dev server has no static pages, so
 * these serve the markup `bear_down standings` writes (cli/src/
 * static_weeks.rs, whose tests pin it) with the real scripts, read from
 * disk; the @smoke test walks the live pages.
 */
const file = (...path: string[]) => readFileSync(join(__dirname, '..', ...path), 'utf8');
const scripts = file('..', 'cli', 'src', 'fan_team.js') + file('..', 'cli', 'src', 'week_bar.js');
const newerJs = file('public', 'newer.js');

/** The weeks of these pages: 15 is over, `now` is being played. */
const address = (place: string, week: number, now: number) => (week === now ? place : `${place}/2026-${week}`);
const label = (week: number, now: number) => (week === now ? `Week ${week} (now)` : `Week ${week}`);
function bar(place: string, picked: number, now = 16): string {
  const arrow = (week: number) => `<a class="week-step" href="${address(place, week, now)}" aria-label="Go to week ${label(week, now).slice(5)}">.</a>`;
  const options = [15, 16, 17].map((week) =>
    `<option value="${address(place, week, now)}" data-week="2026-${week}"${week === picked ? ' selected' : ''}>${label(week, now)}</option>`);
  return `<div class="week-bar">${picked > 15 ? arrow(picked - 1) : ''}<select class="week-picker" aria-label="Week to show on every page" autocomplete="off" disabled>${options.join('')}</select>${picked < 17 ? arrow(picked + 1) : ''}<span class="week-status">Final</span></div>`;
}
const built = '2026-12-24T09:00:00Z';
function html(place: string, picked: number): string {
  const note = picked > 16 ? '<p class="week-note">Week 17 is still to come.</p>\n' : '';
  const newer = picked > 15 ? `<script src="/newer.js" data-from="/api/standings" data-built-at="${built}" defer></script>` : '';
  const menu = ['/schedule', '/standings', '/injuries'].map((path) => `<a href="${path === '/schedule' ? `${path}?week=2026-${picked}` : address(path, picked, 16)}">${path.slice(1)}</a>`);
  return `<!DOCTYPE html><html lang="en-US"><head><meta charset="utf-8"><title>${place} ${picked}</title><script src="/pages.js"></script></head><body>
<nav class="site-nav">${menu.join('')}</nav><main>
${bar(place, picked)}
${note}<h1>${place} ${picked}</h1>
${newer}</main></body></html>`;
}

/** Serves every week's page of `/standings` and `/injuries`, and `fresh` from the live Worker. */
async function site(page: Page, fresh?: { built_at: string; title: string; body: string }): Promise<void> {
  await page.route(/\/(standings|injuries)(\/2026-\d\d)?(\?.*)?$/, (route) => {
    const [, place, week] = /(\/standings|\/injuries)(?:\/2026-(\d\d))?$/.exec(new URL(route.request().url()).pathname) ?? [];
    return route.fulfill({ contentType: 'text/html', body: html(place, Number(week ?? 16)) });
  });
  await page.route('**/pages.js', (route) => route.fulfill({ contentType: 'text/javascript', body: scripts }));
  await page.route('**/newer.js', (route) => route.fulfill({ contentType: 'text/javascript', body: newerJs }));
  await page.route('**/api/standings', (route) => route.fulfill(fresh ? { json: fresh } : { status: 204 }));
}
const picker = (page: Page) => page.getByRole('combobox', { name: 'Week to show on every page' });
const shown = (page: Page) => picker(page).locator('option:checked');
const inMain = (page: Page) => page.locator('main > *:not(script)').evaluateAll((parts) => parts.map((part) => part.className || part.tagName));

test.describe('The picked week on the static pages @req:BEAR-025', () => {
  test('the picker and the arrows open a week\'s own page and keep the team', async ({ page }) => {
    await site(page);
    await page.goto('/standings?team=DET');
    await expect(shown(page)).toHaveText('Week 16 (now)');
    await picker(page).selectOption('Week 15');
    await expect(page).toHaveURL(/\/standings\/2026-15\?team=DET$/);
    await expect(shown(page)).toHaveText('Week 15');
    // The other pages open on it too.
    await page.getByRole('link', { name: 'injuries' }).click();
    await expect(page).toHaveURL(/\/injuries\/2026-15\?team=DET#det$/);
    await expect(shown(page)).toHaveText('Week 15');
    await page.getByRole('link', { name: 'Go to week 16 (now)' }).click();
    await expect(page).toHaveURL(/\/injuries\?team=DET#det$/);
    await page.goBack();
    await expect(shown(page)).toHaveText('Week 15');
    await expect(page.getByRole('link', { name: 'schedule' })).toHaveAttribute('href', '/schedule?team=DET&week=2026-15');
  });

  test('an older ?week= link opens that week\'s page', async ({ page }) => {
    await site(page);
    await page.goto('/standings?team=DET&week=2026-17');
    await expect(page).toHaveURL(/\/standings\/2026-17\?team=DET$/);
    // One the season doesn't have leaves the page as it is.
    await page.goto('/standings?week=2025-03');
    await expect(picker(page)).toBeEnabled();
    await expect(shown(page)).toHaveText('Week 16 (now)');
  });

  test.describe('with script off', () => {
    test.use({ javaScriptEnabled: false });
    test('the arrows still go from week to week', async ({ page }) => {
      await site(page);
      await page.goto('/standings');
      await page.getByRole('link', { name: 'Go to week 15' }).click();
      await expect(page.locator('h1')).toHaveText('/standings 15');
      await expect(picker(page)).toBeDisabled();
    });
  });

  const answer = (now: number, withBar = true) => ({
    built_at: '2026-12-25T09:00:00Z',
    title: 'Fresh',
    body: `<h1>Fresh</h1><p>12-4</p>${withBar ? bar('/standings', now, now) : ''}`,
  });
  for (const [what, path, fresh, heading, week, parts] of [
    ['a fresh answer brings its bar, on top', '/standings', answer(17), 'Fresh', 'Week 17 (now)', ['week-bar', 'H1', 'P']],
    ['one without a bar leaves the page\'s own', '/standings', answer(16, false), 'Fresh', 'Week 16 (now)', ['week-bar', 'H1', 'P']],
    ['a week to come keeps its own bar and note', '/standings/2026-17', answer(16), 'Fresh', 'Week 17', ['week-bar', 'week-note', 'H1', 'P']],
    ['a week\'s own address never turns into the next week', '/standings/2026-16', answer(17), '/standings 16', 'Week 16 (now)', ['week-bar', 'H1']],
  ] as const) {
    test(`newer standings: ${what}`, async ({ page }) => {
      await site(page, fresh);
      const asked = page.waitForResponse('**/api/standings');
      await page.goto(path);
      await asked;
      await expect(page.locator('h1')).toHaveText(heading);
      await expect(shown(page)).toHaveText(week);
      await expect(picker(page)).toBeEnabled();
      expect(await inMain(page)).toEqual(parts);
    });
  }

  test('the live pages show the week picked in the app, with the bar in the same spot', { tag: '@smoke' }, async ({ page }) => {
    test.skip(!process.env.BASE_URL, 'the pages are written at build time; the dev server has none');
    await page.goto('/schedule');
    const top = async () => Math.round((await page.locator('.week-bar').boundingBox())!.y);
    const back = page.getByRole('button', { name: /^Go to week \d+$/ }).first();
    // Only the live guide's own week is there before the season's first is over.
    test.skip(!(await back.isEnabled().catch(() => false)), 'no other week to pick');
    await back.click();
    const week = (await shown(page).textContent())!;
    const spot = await top();
    for (const place of ['Standings', 'Injuries', 'Stats']) {
      await page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: place }).click();
      await expect(page).toHaveURL(new RegExp(`/${place.toLowerCase()}/.*\\d{4}-\\d\\d`));
      await expect(shown(page)).toHaveText(week);
      await expect(picker(page)).toBeEnabled();
      expect(await top()).toBe(spot);
    }
    await page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Schedule' }).click();
    await expect(shown(page)).toHaveText(week);
  });
});
