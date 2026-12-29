import { test, expect, stubFans, type Page } from './app';
import { estimated, guideWithAPick, live, TEAMS, type Guide } from './guides';

/**
 * Checks that read the guides the site really serves, not stubs. The
 * numbers test runs everywhere; the others run only against a deployed
 * site (BASE_URL, the smoke run after each deploy), where the nightly job
 * has written every team's guide and the archive. They only fetch (32 small
 * GETs at most): production is probed, never loaded (PERF-201).
 *
 * The numbers test checks the Bears guide, or on a live run whose Bears
 * guide has no pick left this week, another team's (see guides.ts).
 */
/** "+1.4% Super Bowl odds" or "−1.4% playoff odds" as a fraction: 0.014 or -0.014. */
function shown(text: string): number {
  const m = /^([+−])(<?)([\d.]+)%/.exec(text.trim());
  expect(m, `a signed percentage in ${JSON.stringify(text)}`).not.toBeNull();
  const value = m![2] ? 0 : Number(m![3]) / 100;
  return m![1] === '−' ? -value : value;
}

/** The shown value, rounded to 2 significant figures at most, matches. */
function expectClose(actual: number, expected: number, what: string): void {
  const tolerance = Math.max(Math.abs(expected) * 0.05, 0.00001);
  expect(Math.abs(actual - expected), `${what}: shown ${actual}, guide ${expected}`).toBeLessThanOrEqual(tolerance);
}

test('every pick shows the guide\'s own numbers, with the playoff swing signed for the team picked', { tag: ['@req:BEAR-002', '@smoke'] }, async ({ page, request }) => {
  const { guide, path, picks } = await guideWithAPick(request);
  await stubFans(page);
  // When the guide was built, so no game has kicked off yet.
  await page.clock.setFixedTime(new Date(guide.generated_at));
  await page.goto(path);
  await expect(page.locator('li.game').first()).toBeVisible();

  let checked = 0;
  for (const game of guide.games) {
    const card = page.locator(`li.game[data-game="${game.id}"]`);
    await expect(card).toHaveCount(1);
    if (!estimated(guide, game.id)) {
      // Settled by the calculator, or the team's own game: a proven side is
      // the pick, and no estimate shows (BEAR-001).
      const side = guide.proven?.sides.find((s) => s.id === game.id);
      if (side) {
        await expect(card.locator('.pick .root')).toHaveText(/^Root for the /);
        await expect(card.locator('.impact')).toHaveCount(0);
        checked += 1;
      }
      continue;
    }
    // The rules make the pick where they can (BEAR-024); the numbers are
    // there when the odds have one too, signed for the pick.
    const pick = guide.clinch?.moves?.find((side) => side.id === game.id)?.root_for ?? game.champion.root_for;
    if (game.champion.root_for === null) {
      await expect(card.locator('.impact')).toHaveCount(0);
      continue;
    }
    const gain = (swing: number) => (pick === game.home ? swing : -swing);
    // Behind "Why it matters", never on the card itself.
    await expect(card.locator('.game-main')).not.toContainText('%');
    expectClose(shown((await card.locator('.why-disclosure .impact').first().textContent()) ?? ''), gain(game.champion.swing), `${game.id} Super Bowl`);
    if (game.playoffs.root_for !== null) {
      expectClose(shown((await card.locator('.why-disclosure .impact.secondary').textContent()) ?? ''), gain(game.playoffs.swing), `${game.id} playoffs for ${pick}`);
    }
    checked += 1;
  }
  if (picks) {
    expect(checked, 'at least one pick to check').toBeGreaterThan(0);
  } else {
    // Every card rendered with no pick, as the guide says; nothing more to compare.
    test.info().annotations.push({ type: 'no-picks', description: 'no team\'s live guide has a pick left this week' });
  }
});

test.describe('Generated files on the deployed site', () => {
  test.skip(!live, 'needs the nightly files, so only against a deployed site (BASE_URL)');

  test('every team has its own guide, and another team\'s opens on the page', { tag: ['@req:BEAR-012', '@smoke'] }, async ({ page, request }) => {
    for (const team of TEAMS.filter((t) => t !== 'CHI')) {
      const response = await request.get(`/teams/${team}.json`);
      expect(response.ok(), `/teams/${team}.json`).toBe(true);
      const guide: Guide = await response.json();
      expect(guide.team, `/teams/${team}.json`).toBe(team);
      expect(guide.games.length, `${team} has games`).toBeGreaterThan(0);
    }

    const chiefs: Guide = await (await request.get('/teams/KC.json')).json();
    await stubFans(page);
    await page.clock.setFixedTime(new Date(chiefs.generated_at));
    await page.goto('/teams/KC?arm=a');
    await expect(page.locator('.bears h2')).toContainText('Kansas City Chiefs');
    await expect(page.locator('li.game')).toHaveCount(chiefs.games.length);
    await expect(page.locator('.explain')).toContainText("the Chiefs' Super Bowl chances");
  });

  test('the real archive opens its newest past week', { tag: ['@req:BEAR-012', '@req:BEAR-014', '@smoke'] }, async ({ page, request }) => {
    const index = await request.get('/archive/index.json');
    expect(index.ok(), '/archive/index.json').toBe(true);
    const current: { season: number; week: number | null } = await (await request.get('/rooting.json')).json();
    const weeks: { season: number; week: number }[] = (await index.json()).weeks;
    const past = weeks.filter((w) => !(w.season === current.season && w.week === current.week));
    expect(past.length, 'past weeks in the archive').toBeGreaterThan(0);
    const newest = past.reduce((a, b) => (b.season * 100 + b.week > a.season * 100 + a.week ? b : a));
    const file = `/archive/${newest.season}-week-${String(newest.week).padStart(2, '0')}.json`;
    const week: Guide = await (await request.get(file)).json();

    await stubFans(page);
    await page.goto('/?arm=a');
    await expect(page.locator('li.game').first()).toBeVisible();
    const picker = page.getByLabel('Week to show on every page');
    await picker.selectOption(`${newest.season}-${String(newest.week).padStart(2, '0')}`);
    await expect(page.getByRole('note')).toContainText("You're looking at");
    await expect(page.locator('li.game')).toHaveCount(week.games.length);
    // What was certain then, once something was (decision 0028).
    await expect(page.getByRole('heading', { name: "What's certain" })).toHaveCount(week.clinch ? 1 : 0);

    // Schedule has that week's final scores (BEAR-018).
    await page.getByRole('navigation', { name: 'Site menu' }).getByRole('link', { name: 'Schedule' }).click();
    await expect(page.locator('.week-game.final')).toHaveCount(week.games.length);

    // Every other team has the same weeks in archive/teams/<team>/.
    for (const team of TEAMS.filter((t) => t !== 'CHI')) {
      const path = `/archive/teams/${team}/${newest.season}-week-${String(newest.week).padStart(2, '0')}.json`;
      const response = await request.get(path);
      expect(response.ok(), path).toBe(true);
      const guide: Guide = await response.json();
      expect(guide.team, path).toBe(team);
      expect(guide.week, path).toBe(newest.week);
    }
  });
});
