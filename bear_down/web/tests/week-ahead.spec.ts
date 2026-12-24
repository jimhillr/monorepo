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
 * What the schedule shows for a guide is checked on the pretend device
 * (`src/screens.rs`); these need the browser: axe, and the goal tab
 * followed across the menu.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

/** Before the week's first kickoff, so every game still shows its pick. */
const BEFORE_THE_WEEK = new Date('2026-11-24T12:00:00-05:00');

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
  return { ...sample, games, generated_at: BEFORE_THE_WEEK.toISOString() };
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

test.beforeEach(({ page }) => page.clock.setFixedTime(BEFORE_THE_WEEK));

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
  return { ...sample, games: rest, played, generated_at: BEFORE_THE_WEEK.toISOString() };
}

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
