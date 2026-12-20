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
    await expect(page.getByRole('group', { name: /^Feedback on .+ at .+$/ })).toHaveCount(0);
    await expect(page.locator('.banner')).toHaveCount(0);
    await expect(page.locator('.privacy')).toHaveCount(0);
    await expect(page.getByText(/^Rebuilt 2026-11-27 06:00 UTC/)).toBeVisible();
    // Switching tabs on a past week reports no exposure.
    await page.getByRole('button', { name: 'Make the playoffs' }).click();
    await expect(page.locator('.explain')).toContainText('making the playoffs');
    await info.attach('past-week-phone', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

    await page.getByRole('button', { name: 'Back to this week' }).click();
    await expect(page.locator('.bears .week')).toHaveText(currentHeading);
    if (currentWeek !== null) {
      await expect(page.getByRole('group', { name: /^Feedback on .+ at .+$/ }).first()).toBeVisible();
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
    await expect(page.getByRole('heading', { name: 'Past weeks' })).toHaveCount(0);
  });
});
