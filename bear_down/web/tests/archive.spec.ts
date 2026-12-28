import { test, expect, consent, stubFans, type Page } from './app';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The picked week (BEAR-025): past weeks from the archive
 * (docs/plans/2026-11-archive.md) and weeks still to come. The deploy
 * builds archive/ and ahead/, so these tests stub them with this
 * week's sample guide relabelled, and stub what fans
 * send, to check that another week sends nothing. The words for each case
 * (a week that fails to load, no archive, "We said then") are checked on the
 * pretend device (`src/screens/past_weeks.rs`, E2E-001); this needs the
 * browser to load the files and for the address.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

type ArchiveEntry = { season: number; week: number };

function pastWeek(season: number, week: number) {
  return { ...sample, season, week, round: null, generated_at: '2026-11-27T06:00:00Z', banner: null };
}

function weekLabel(entry: ArchiveEntry): string {
  return `Week ${entry.week}, ${entry.season} season`;
}

/** The week in the picker, whose season is the one being played. */
function weekName(entry: ArchiveEntry): string {
  return `Week ${entry.week}`;
}

async function stubArchive(page: Page, weeks: ArchiveEntry[]): Promise<void> {
  await page.route('**/archive/index.json', (route) => route.fulfill({ json: { weeks } }));
  await page.route(/\/archive\/(\d{4})-week-(\d\d)\.json$/, (route) => {
    const match = /\/archive\/(\d{4})-week-(\d\d)\.json$/.exec(route.request().url());
    const season = Number(match?.[1]);
    const week = Number(match?.[2]);
    return route.fulfill({ json: pastWeek(season, week) });
  });
}

/** What the page published for `week`, for "We said then" (BEAR-016). */
async function stubPublished(page: Page, week: ArchiveEntry): Promise<void> {
  const said = {
    ...week,
    published_at: '2026-11-17T06:00:00Z',
    model: '2026-11-15',
    teams: { CHI: { playoffs: 0.41, champion: 0.031 } },
    games: [],
  };
  await page.route('**/archive/published.json', (route) => route.fulfill({ json: { weeks: [said] } }));
}

/** The guide of `week` in `/ahead`, for a week still to come. */
async function stubAhead(page: Page, weeks: ArchiveEntry[]): Promise<void> {
  await page.route('**/ahead/index.json', (route) => route.fulfill({ json: { weeks } }));
  await page.route(/\/ahead\/(\d{4})-week-(\d\d)\.json$/, (route) => {
    const match = /\/ahead\/(\d{4})-week-(\d\d)\.json$/.exec(route.request().url());
    return route.fulfill({ json: { ...pastWeek(Number(match?.[1]), Number(match?.[2])), played: [] } });
  });
}

const picker = (page: Page) => page.getByLabel('Week to show on every page');
/** The week the bar shows. */
const shown = (page: Page) => picker(page).locator('option:checked');

test.describe('Past weeks @req:BEAR-014', () => {
  test('the picker shows a past week without feedback, and goes back', { tag: '@smoke' }, async ({ page, request }, info) => {
    const live = await (await request.get('/rooting.json')).json();
    const season: number = live.season;
    const currentWeek: number | null = typeof live.week === 'number' ? live.week : null;
    const past1: ArchiveEntry =
      currentWeek !== null && currentWeek > 2 ? { season, week: currentWeek - 1 } : { season: season - 1, week: 17 };
    const past2: ArchiveEntry =
      currentWeek !== null && currentWeek > 2 ? { season, week: currentWeek - 2 } : { season: season - 1, week: 16 };
    const entries: ArchiveEntry[] =
      currentWeek !== null ? [past2, past1, { season, week: currentWeek }] : [past2, past1];

    await consent(page, ['experiment', 'measurement']);
    const events = await stubFans(page);
    await stubArchive(page, entries);
    await stubPublished(page, past1);
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();
    if (currentWeek !== null) {
      await expect.poll(() => events.length).toBe(1);
    }
    const currentWeekName = (await shown(page).textContent()) ?? '';

    // In order, with this week, which the live guide shows, once.
    const offered = picker(page).locator('option');
    await expect(offered.filter({ hasText: '(now)' })).toHaveCount(1);
    await expect(offered.nth(0)).toHaveText(weekName(past2));
    await expect(offered.nth(1)).toHaveText(weekName(past1));
    await expect(offered.nth(2)).toHaveText(currentWeekName);
    await info.attach('picker-phone', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

    await picker(page).selectOption({ label: weekName(past1) });
    await expect(page.getByRole('note')).toContainText(`You're looking at ${weekLabel(past1)}, rebuilt with today's model`);
    await expect(page.getByRole('note')).toContainText('We said then: Bears: 41% to make the playoffs');
    await expect(shown(page)).toHaveText(weekName(past1));
    await expect(page.locator('li.game').first()).toBeVisible();
    await expect(page.locator('li.game .disagree')).toHaveCount(0);
    await expect(page.locator('.banner')).toHaveCount(0);
    await expect(page.locator('.privacy')).toHaveCount(0);
    await expect(page.getByText(/^Rebuilt Fri, Nov 27 · 1:00 AM ET/)).toBeVisible();
    // Switching tabs on a past week reports no exposure.
    await page.getByRole('button', { name: 'Make the playoffs' }).click();
    await expect(page.locator('.explain')).toContainText('playoff chance');
    await info.attach('past-week-phone', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

    // Another week replaces it; the record has nothing for that one.
    await picker(page).selectOption({ label: weekName(past2) });
    await expect(shown(page)).toHaveText(weekName(past2));
    await expect(page.locator('.said-then')).toHaveCount(0);

    await page.getByRole('button', { name: 'Back to this week' }).click();
    await expect(shown(page)).toHaveText(currentWeekName);
    if (currentWeek !== null) {
      await expect(page.locator('li.game .disagree[role="group"]').first()).toBeAttached();
    }
    await expect(picker(page)).toHaveValue('');
    expect(events.filter((e) => e.kind === 'exposure')).toHaveLength(events.length);
    if (currentWeek !== null) {
      expect(events.every((e) => e.week === currentWeek)).toBe(true);
    }
  });

  // The weeks and the guide are stubbed, so this one needs no live week.
  const week11: ArchiveEntry = { season: 2025, week: 11 };
  const week10: ArchiveEntry = { season: 2025, week: 10 };

  test('a past week is in the address: Back returns, and a link or a reload opens on it', async ({ page }) => {
    await stubArchive(page, [week10, week11]);
    await page.goto('/?arm=a');
    const thisWeek = (await shown(page).textContent()) ?? '';
    await picker(page).selectOption({ label: weekName(week11) });
    await expect(page).toHaveURL(/\/\?arm=a&week=2025-11$/);
    await expect(page).toHaveTitle('Week 11, 2025 season: Bear Down');
    await picker(page).selectOption({ label: weekName(week10) });
    await expect(page).toHaveURL(/\/\?arm=a&week=2025-10$/);

    await page.goBack();
    await expect(shown(page)).toHaveText(weekName(week11));
    await expect(picker(page)).toHaveValue('2025-11');
    await page.goBack();
    await expect(page).toHaveURL(/\/\?arm=a$/);
    await expect(shown(page)).toHaveText(thisWeek);
    await expect(page.getByRole('note')).toHaveCount(0);
    await page.goForward();
    await expect(shown(page)).toHaveText(weekName(week11));

    await page.reload();
    await expect(shown(page)).toHaveText(weekName(week11));
    await expect(picker(page)).toHaveValue('2025-11');
    await page.getByRole('button', { name: 'Back to this week' }).click();
    await expect(page).toHaveURL(/\/\?arm=a$/);
    await expect(shown(page)).toHaveText(thisWeek);

    // The menu keeps the picked week, in the address of every place.
    await page.goBack();
    await expect(shown(page)).toHaveText(weekName(week11));
    const menu = page.getByRole('navigation', { name: 'Site menu' });
    await menu.getByRole('link', { name: 'Schedule' }).click();
    await expect(page).toHaveURL(/\/schedule\?arm=a&week=2025-11$/);
    await expect(page.getByRole('heading', { level: 2 })).toHaveText('Schedule: Week 11');
    await menu.getByRole('link', { name: 'Watch' }).click();
    await expect(page).toHaveURL(/\/watch\?arm=a&week=2025-11$/);
    await expect(shown(page)).toHaveText(weekName(week11));
    await expect(menu.getByRole('link', { name: 'Standings' })).toHaveAttribute('href', '/standings/2025-11');
    await menu.getByRole('link', { name: 'Picks' }).click();
    await expect(page).toHaveURL(/\/\?arm=a&week=2025-11$/);
    await expect(shown(page)).toHaveText(weekName(week11));
  });

  test('a link to a team\'s past week opens on both, and Back brings the team back', async ({ page }) => {
    await stubArchive(page, [week11]);
    for (const team of ['KC', 'DET']) {
      const guide = { ...sample, team, banner: null };
      await page.route(`**/teams/${team}.json`, (route) => route.fulfill({ json: guide }));
      await page.route(`**/archive/teams/${team}/2025-week-11.json`, (route) =>
        route.fulfill({ json: { ...pastWeek(2025, 11), team } }));
    }
    const team = page.locator('.bears h2');
    await page.goto('/?team=KC&week=2025-11');
    await expect(team).toContainText('Kansas City Chiefs');
    await expect(shown(page)).toHaveText(weekName(week11));
    await page.getByRole('button', { name: 'Back to this week' }).click();
    await page.getByLabel('Your team').selectOption({ label: 'Detroit Lions' });
    await expect(page).toHaveURL(/\/teams\/DET$/);
    await picker(page).selectOption({ label: weekName(week11) });
    await expect(page).toHaveURL(/\/teams\/DET\?week=2025-11$/);
    await expect(team).toContainText('Detroit Lions');
    // Picking a team keeps the week.
    await page.getByLabel('Your team').selectOption({ label: 'Kansas City Chiefs' });
    await expect(page).toHaveURL(/\/teams\/KC\?week=2025-11$/);
    await expect(shown(page)).toHaveText(weekName(week11));
    await expect(team).toContainText('Kansas City Chiefs');
    await page.goBack();
    await expect(page).toHaveURL(/\/teams\/DET$/);
    await expect(team).toContainText('Detroit Lions');
  });

  test('a link to a week the archive doesn\'t have says so, and one that names no week opens this week', async ({ page }) => {
    await stubArchive(page, [week11]);
    await page.goto('/?week=2024-05');
    await expect(page.locator('.status.error')).toHaveText(
      "Couldn't load the guide for Week 5, 2024 season. It isn't one of this season's weeks.");
    await page.getByRole('button', { name: 'Back to this week' }).click();
    await expect(page).toHaveURL(/\/$/);
    await expect(page.locator('li.game').first()).toBeVisible();

    await page.goto('/?week=soon');
    await expect(page).toHaveURL(/\/$/);
    await expect(page.locator('li.game').first()).toBeVisible();
    await expect(page.getByRole('note')).toHaveCount(0);
  });
});

test.describe('Weeks still to come @req:BEAR-025', () => {
  // The sample guide's own season and week, whatever the site is on.
  const next: ArchiveEntry = { season: sample.season, week: sample.week + 1 };
  const name = weekName(next);

  test('next week shows on every page as things stand, and a link opens on it', async ({ page }, info) => {
    await page.route('**/rooting.json', (route) => route.fulfill({ json: sample }));
    await stubArchive(page, []);
    await stubAhead(page, [next]);
    await page.goto('/');
    await page.getByRole('button', { name: `Go to week ${next.week}` }).click();
    await expect(shown(page)).toHaveText(name);
    await expect(page).toHaveURL(new RegExp(`/\\?week=${next.season}-${next.week}$`));
    await expect(page.locator('.ahead-note')).toContainText(`Games before week ${next.week} are still to be played`);
    await expect(page.locator('li.game').first()).toBeVisible();
    // Nothing to give feedback on until it is played.
    await expect(page.locator('li.game .disagree')).toHaveCount(0);
    await info.attach('next-week', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

    const menu = page.getByRole('navigation', { name: 'Site menu' });
    await menu.getByRole('link', { name: 'Schedule' }).click();
    await expect(shown(page)).toHaveText(name);
    await expect(page.locator('.week-game').first()).toBeVisible();
    await menu.getByRole('link', { name: 'Watch' }).click();
    await expect(page.locator('.watch-week')).toContainText(`${name}: `);

    await page.reload();
    await expect(shown(page)).toHaveText(name);
    await expect(page).toHaveTitle(`Watch, week ${next.week}, ${next.season} season: Bear Down`);
    await page.getByRole('button', { name: /^Go to week \d+ \(now\)$/ }).click();
    await expect(page).toHaveURL(/\/watch$/);
    await expect(page.locator('.watch-week')).toHaveCount(0);
  });
});
