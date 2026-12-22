import { test, expect, consent, type Page } from './app';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The archive of past weeks (docs/plans/2026-11-archive.md, phase 2). The
 * deploy builds archive/ (phase 3), so these tests stub it with this
 * week's sample guide relabelled as earlier weeks, and stub the telemetry
 * Worker to check that a past week sends nothing.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

type ArchiveEntry = { season: number; week: number };

function pastWeek(season: number, week: number) {
  return { ...sample, season, week, round: null, generated_at: '2026-11-27T06:00:00Z', banner: null };
}

function weekLabel(entry: ArchiveEntry): string {
  return `Week ${entry.week}, ${entry.season} season`;
}

async function stubArchive(page: Page, weeks: number[] | ArchiveEntry[]): Promise<void> {
  const entries: ArchiveEntry[] = weeks.map((w) => (typeof w === 'number' ? { season: 2026, week: w } : w));
  await page.route('**/archive/index.json', (route) => route.fulfill({ json: { weeks: entries } }));
  await page.route(/\/archive\/(\d{4})-week-(\d\d)\.json$/, (route) => {
    const match = /\/archive\/(\d{4})-week-(\d\d)\.json$/.exec(route.request().url());
    const season = Number(match?.[1]);
    const week = Number(match?.[2]);
    return route.fulfill({ json: pastWeek(season, week) });
  });
}

async function stubTelemetry(page: Page): Promise<Record<string, unknown>[]> {
  const events: Record<string, unknown>[] = [];
  await page.route('**/jimhillr-telemetry.*/event', async (route) => {
    events.push(JSON.parse(route.request().postData() ?? 'null'));
    await route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } });
  });
  return events;
}

const picker = (page: Page) => page.getByLabel('See what the guide says about an earlier week');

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
    const events = await stubTelemetry(page);
    await stubArchive(page, entries);
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();
    if (currentWeek !== null) {
      await expect.poll(() => events.length).toBe(1);
    }
    const currentHeading = (await page.locator('.bears .week').textContent()) ?? '';

    // Newest first, without this week, which the live guide shows.
    await expect(picker(page).locator('option')).toHaveText(['This week', weekLabel(past1), weekLabel(past2)]);
    await info.attach('picker-phone', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

    await picker(page).selectOption({ label: weekLabel(past1) });
    await expect(page.getByRole('note')).toContainText(`You're looking at ${weekLabel(past1)}, rebuilt with today's model`);
    await expect(page.locator('.bears .week')).toHaveText(weekLabel(past1));
    await expect(page.locator('li.game').first()).toBeVisible();
    await expect(page.locator('li.game .disagree')).toHaveCount(0);
    await expect(page.locator('.banner')).toHaveCount(0);
    await expect(page.locator('.privacy')).toHaveCount(0);
    await expect(page.getByText(/^Rebuilt 2026-11-27 06:00 UTC/)).toBeVisible();
    // Switching tabs on a past week reports no exposure.
    await page.getByRole('button', { name: 'Make the playoffs' }).click();
    await expect(page.locator('.explain')).toContainText('playoff chance');
    await info.attach('past-week-phone', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

    await page.getByRole('button', { name: 'Back to this week' }).click();
    await expect(page.locator('.bears .week')).toHaveText(currentHeading);
    if (currentWeek !== null) {
      await expect(page.locator('li.game .disagree[role="group"]').first()).toBeAttached();
    }
    await expect(picker(page)).toHaveValue('');
    expect(events.filter((e) => e.kind === 'exposure')).toHaveLength(events.length);
    if (currentWeek !== null) {
      expect(events.every((e) => e.week === currentWeek)).toBe(true);
    }
  });

  test('another past week replaces the one showing', async ({ page }) => {
    await stubTelemetry(page);
    await stubArchive(page, [10, 11]);
    await page.goto('/?arm=a');
    await picker(page).selectOption({ label: 'Week 11, 2026 season' });
    await expect(page.locator('.bears .week')).toHaveText('Week 11, 2026 season');
    await picker(page).selectOption({ label: 'Week 10, 2026 season' });
    await expect(page.locator('.bears .week')).toHaveText('Week 10, 2026 season');
    await picker(page).selectOption({ label: 'This week' });
    await expect(page.locator('.bears .week')).toHaveText('Week 12, 2026 season');
  });

  test('a past week that fails to load says so', async ({ page }) => {
    await stubTelemetry(page);
    await stubArchive(page, [11]);
    await page.route('**/archive/2026-week-11.json', (route) => route.fulfill({ status: 404, body: 'Not found' }));
    await page.goto('/?arm=a');
    await picker(page).selectOption({ label: 'Week 11, 2026 season' });
    await expect(page.locator('.status.error')).toContainText("Couldn't load the guide for Week 11, 2026 season.");
    await page.getByRole('button', { name: 'Back to this week' }).click();
    await expect(page.locator('li.game').first()).toBeVisible();
  });

  test('without an archive there is no picker', async ({ page }) => {
    await stubTelemetry(page);
    await page.route('**/archive/index.json', (route) => route.fulfill({ status: 404, body: 'Not found' }));
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();
    await expect(picker(page)).toHaveCount(0);
  });
});

/**
 * "We said then" (BEAR-016): a recorded week shows what the page published
 * beside the rebuilt guide, from archive/published.json; a week from before
 * the record keeps the note alone.
 */
test.describe('What the page said then @req:BEAR-016', () => {
  const published = {
    weeks: [
      {
        season: 2026,
        week: 11,
        published_at: '2026-11-17T06:00:00Z',
        model: '2026-11-15',
        teams: { CHI: { playoffs: 0.41, champion: 0.031 }, GB: { playoffs: 0.8, champion: 0.1 } },
        games: [
          { id: '2026_11_CHI_GB', away: 'CHI', home: 'GB', home_win_probability: 0.62, odds_source: 'line', published_at: '2026-11-17T06:00:00Z', model: '2026-11-15' },
          { id: '2026_11_DET_MIN', away: 'DET', home: 'MIN', home_win_probability: 0.3, odds_source: 'elo', published_at: '2026-11-20T06:00:00Z', model: '2026-11-19' },
        ],
      },
    ],
  };

  test('a recorded week shows the odds published then, with their model', async ({ page }, info) => {
    await stubTelemetry(page);
    await stubArchive(page, [10, 11]);
    await page.route('**/archive/published.json', (route) => route.fulfill({ json: published }));
    await page.goto('/?arm=a');
    await picker(page).selectOption({ label: 'Week 11, 2026 season' });
    const note = page.getByRole('note');
    await expect(note).toContainText("rebuilt with today's model");
    await expect(note).toContainText('We said then: Bears: 41% to make the playoffs, 3.1% to win the Super Bowl.');
    await expect(note).toContainText('Published 2026-11-17 06:00 UTC by model 2026-11-15.');
    await note.getByText("Each game's win chance then (2)").click();
    await expect(note.locator('li')).toHaveText(['Packers 62% to beat the Bears', 'Lions 70% to beat the Vikings (model 2026-11-19)']);
    await info.attach('said-then-phone', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

    await picker(page).selectOption({ label: 'Week 10, 2026 season' });
    await expect(page.locator('.bears .week')).toHaveText('Week 10, 2026 season');
    await expect(note).toContainText("rebuilt with today's model");
    await expect(note.locator('.said-then')).toHaveCount(0);
  });

  test('without the file every week keeps the note alone', async ({ page }) => {
    await stubTelemetry(page);
    await stubArchive(page, [11]);
    await page.route('**/archive/published.json', (route) => route.fulfill({ status: 404, body: 'Not found' }));
    await page.goto('/?arm=a');
    await picker(page).selectOption({ label: 'Week 11, 2026 season' });
    await expect(page.locator('.bears .week')).toHaveText('Week 11, 2026 season');
    await expect(page.getByRole('note')).toContainText("rebuilt with today's model");
    await expect(page.locator('.said-then')).toHaveCount(0);
  });
});
