import { test, expect, type Page } from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The week ahead (BEAR-018, decision 0018): the schedule view opens with
 * every game of the guide's week in kickoff order, with its time, line,
 * win chance, channel and what it means for the fan's team. The sample
 * guide gets the fields the CLI adds (`spread_line`, `tv`) here, and its
 * second game is moved to the Bears so the team's own game is marked.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

type Game = {
  id: string;
  gameday: string;
  gametime: string | null;
  away: string;
  home: string;
  spread_line?: number;
  tv?: object;
};

function weekAhead(): object {
  const games: Game[] = sample.games.map((game: Game, index: number) => ({
    ...game,
    spread_line: index === 0 ? -3.5 : undefined,
    home: index === 1 ? sample.team : game.home,
    tv:
      index === 0
        ? { outlets: ['PRIME'], regional: false, source: 'Thursday night window: https://example.com/tnf', checked: '2026-12-05' }
        : { outlets: ['FOX'], regional: true, source: null, checked: null },
  }));
  // Shuffle so the page has to put them in kickoff order itself.
  games.reverse();
  return { ...sample, games, generated_at: new Date().toISOString() };
}

async function serve(page: Page, body: object): Promise<void> {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.route('**/rooting.json', (route) =>
    route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(body) }),
  );
}

const section = (page: Page) => page.locator('section.week-ahead');

/** "2026-12-06" + "13:00" as a sortable key, nulls last on their day. */
const key = (game: Game) => `${game.gameday} ${game.gametime ?? '99:99'}`;

test(
  'the week ahead lists every game in kickoff order',
  { tag: ['@req:BEAR-018'] },
  async ({ page }) => {
    await serve(page, weekAhead());
    await page.goto('/schedule');
    await expect(section(page).getByRole('heading', { level: 2 })).toContainText('Schedule: ');
    const rows = section(page).locator('li.week-game');
    await expect(rows).toHaveCount(sample.games.length);
    const ids = await rows.evaluateAll((items) => items.map((item) => item.getAttribute('data-game')));
    // Ties keep the order the file lists them in.
    const served = (weekAhead() as { games: Game[] }).games;
    const expected = [...served].sort((a: Game, b: Game) => key(a).localeCompare(key(b))).map((g: Game) => g.id);
    expect(ids).toEqual(expected);

    // The first sample game carries the line and a dated, linked channel.
    const first = section(page).locator(`li[data-game="${sample.games[0].id}"]`);
    await expect(first).toContainText(/Line: \w+ by 3\.5/);
    await expect(first).toContainText(/to win/);
    await expect(first.locator('.week-tv')).toContainText('TV: Prime Video (checked Sat, Dec 5, source)');
    await expect(first.locator('.week-tv a')).toHaveAttribute('href', 'https://example.com/tnf');
    // The others are Sunday afternoon FOX games, by the league's rule.
    const other = rows.filter({ hasNot: page.locator(`[data-game="${sample.games[0].id}"]`) }).first();
    await expect(other.locator('.week-tv')).toContainText('FOX, in some markets (Sunday afternoon rule)');
    // The team's own game is marked.
    await expect(section(page).locator('li.week-game.own')).toHaveAttribute('data-game', sample.games[1].id);
    // Every game says what it means for the team.
    await expect(section(page).locator('.week-matters')).toHaveCount(sample.games.length);

    // Sources and build time, and no stale warning for a fresh build.
    await expect(section(page).locator('.week-source')).toContainText('nflverse (CC-BY-4.0)');
    await expect(section(page).locator('.week-stale')).toHaveCount(0);
    // The watch plan has its own place in the menu (decision 0021).
    await expect(page.locator('section.watch')).toHaveCount(0);
    await expect(
      page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Schedule' }),
    ).toHaveAttribute('aria-current', 'page');
  },
);

test('the week ahead says when the guide is old', { tag: ['@req:BEAR-018'] }, async ({ page }) => {
  await serve(page, { ...weekAhead(), generated_at: '2026-01-01T00:00:00Z' });
  await page.goto('/schedule');
  await expect(section(page).locator('.week-stale')).toContainText('Not updated since 2026-01-01 00:00 UTC');
});

test('an older guide without lines or channels still shows the week', async ({ page }) => {
  await serve(page, sample);
  await page.goto('/schedule');
  await expect(section(page).locator('li.week-game')).toHaveCount(sample.games.length);
  await expect(section(page).locator('li.week-game').first()).not.toContainText('Line:');
  await expect(section(page).locator('.week-tv').first()).toHaveText('TV: not listed');
});

test('the week ahead passes axe', async ({ page }) => {
  await serve(page, partlyPlayed());
  await page.goto('/schedule');
  await expect(section(page).locator('li.week-game').first()).toBeVisible();
  const results = await new AxeBuilder({ page }).include('section.week-ahead').analyze();
  expect(results.violations).toEqual([]);
});

/**
 * The sample week with its first two games finished (Jim, 2026-12-14:
 * every game of the week, finished ones as the final score and whether it
 * was good or bad for the team, opening onto what we said before).
 */
function partlyPlayed(): object {
  const [a, b, ...rest] = sample.games;
  const played = [
    // We rooted for the away team, and it won.
    { ...a, away_score: 27, home_score: 20, spread_line: -3.5, champion: { root_for: a.away, tier: 'matters', swing: -0.0019 } },
    // We rooted for the away team, and it lost.
    { ...b, away_score: 10, home_score: 24, champion: { root_for: b.away, tier: 'small', swing: -0.0004 } },
  ].map(({ playoffs, nfc_north, odds_source, ...game }) => game);
  return { ...sample, games: rest, played, generated_at: new Date().toISOString() };
}

test(
  'finished games show the final score and whether it was good or bad, opening onto what we said',
  { tag: ['@req:BEAR-018'] },
  async ({ page }) => {
    await serve(page, partlyPlayed());
    await page.goto('/schedule');
    await expect(section(page).locator('li.week-game')).toHaveCount(sample.games.length);
    const [a, b] = sample.games;
    const good = section(page).locator(`li.final[data-game="${a.id}"]`);
    await expect(good.locator('summary')).toContainText('Final');
    await expect(good.locator('summary')).toContainText(/27, \w+ 20/);
    await expect(good.locator('summary')).toContainText('Good for the Bears');
    // Collapsed: no prediction until it is opened, then in the past tense.
    await expect(good.getByText('We rooted for the')).toBeHidden();
    await good.locator('summary').click();
    await expect(good.getByText('We rooted for the')).toBeVisible();
    await expect(good).toContainText(/The line was \w+ by 3\.5\./);
    await expect(good).toContainText(/We had the \w+ \d+% to win\./);
    const bad = section(page).locator(`li.final[data-game="${b.id}"]`);
    await expect(bad.locator('summary')).toContainText('Bad for the Bears');
    await expect(bad.locator('summary')).toContainText(/24, \w+ 10/);
    // Games still to come keep their predictions.
    await expect(section(page).locator('li.week-game:not(.final) .week-matters')).toHaveCount(sample.games.length - 2);
  },
);

test(
  'the week ahead follows the goal tab picked in the guide',
  { tag: ['@req:BEAR-018'] },
  async ({ page }) => {
    await serve(page, weekAhead());
    await page.goto('/?arm=a');
    const menu = page.getByRole('navigation', { name: 'Site menu' });
    const picks = section(page).locator('.week-matters.pick');
    const pill = (id: string) => section(page).locator(`li[data-game="${id}"] .week-matters`);
    const schedule = () => menu.getByRole('link', { name: 'Schedule' }).click();
    const guide = () => menu.getByRole('link', { name: 'Picks' }).click();

    // The Super Bowl goal until the fan picks another.
    await schedule();
    await expect(pill('2026_12_SEA_SF')).toContainText('Seahawks');
    for (const each of await picks.all()) await expect(each).toContainText(/Super Bowl odds$/);

    // Make the playoffs in the guide: the schedule ranks nothing, but its
    // pills now say what each game means for the playoffs.
    await guide();
    await page.getByRole('button', { name: 'Make the playoffs' }).click();
    await schedule();
    await expect(pill('2026_12_SEA_SF')).toContainText('49ers');
    await expect(pill('2026_12_KC_BUF')).not.toContainText('Chiefs');
    await expect(picks).not.toHaveCount(0);
    for (const each of await picks.all()) await expect(each).toContainText(/playoff odds$/);

    // The NFC North goal, offered on the Bears' guide.
    await guide();
    await expect(page.getByRole('button', { name: 'Make the playoffs' })).toHaveAttribute('aria-pressed', 'true');
    await page.getByRole('button', { name: 'NFC North' }).click();
    await schedule();
    await expect(pill('2026_12_NYG_IND')).toContainText(/Colts.*NFC North odds$/);
    for (const each of await picks.all()) await expect(each).toContainText(/NFC North odds$/);

    // The guide still shows the tab the fan picked.
    await guide();
    await expect(page.getByRole('button', { name: 'NFC North' })).toHaveAttribute('aria-pressed', 'true');
  },
);
