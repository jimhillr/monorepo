import { test, expect, consent, type Page } from './app';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * BEAR-012: a fan can pick any team and get its guide (decision 0011). The
 * deploy writes teams/<team>.json; these tests stub it with this week's
 * sample guide relabelled as another team's, and stub the telemetry Worker
 * to check that another team's feedback and views name that team.
 */
const sample = JSON.parse(readFileSync(join(__dirname, '..', 'public', 'rooting.json'), 'utf8'));

function guideFor(team: string) {
  return { ...sample, team, banner: null };
}

async function stubTeams(page: Page): Promise<string[]> {
  const fetched: string[] = [];
  await page.route(/\/teams\/([A-Z]+)\.json$/, (route) => {
    const team = /teams\/([A-Z]+)\.json$/.exec(route.request().url())?.[1] ?? '';
    fetched.push(team);
    return route.fulfill({ json: guideFor(team) });
  });
  return fetched;
}

async function stubTelemetry(page: Page): Promise<Record<string, unknown>[]> {
  const events: Record<string, unknown>[] = [];
  await page.route('**/jimhillr-telemetry.*/event', async (route) => {
    events.push(JSON.parse(route.request().postData() ?? 'null'));
    await route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } });
  });
  return events;
}

const picker = (page: Page) => page.getByLabel('Your team');
const feedback = (page: Page) => page.getByRole('group', { name: /^Feedback on .+ at .+$/ });

test.describe('Any team', { tag: '@req:BEAR-012' }, () => {
  test('picking a team shows its guide and puts it in the link; a plain visit opens on the Bears', { tag: '@smoke' }, async ({ page }, info) => {
    // Views are counted only with consent (design_system decision 0001).
    await consent(page, ['experiment', 'measurement']);
    const events = await stubTelemetry(page);
    const fetched = await stubTeams(page);
    await page.goto('/?arm=a');
    await expect(page.locator('.bears h2')).toContainText('Chicago Bears');
    await expect(picker(page)).toHaveValue('CHI');
    await expect(picker(page).locator('option')).toHaveCount(32);
    await expect.poll(() => events.length).toBe(1);

    await picker(page).selectOption({ label: 'Kansas City Chiefs' });
    await expect(page.locator('.bears h2')).toContainText('Kansas City Chiefs');
    await expect(page).toHaveURL(/\?arm=a&team=KC$/);
    // The Chiefs' colors (decision 0012): a variant of the bears theme.
    const html = page.locator('html');
    await expect(html).toHaveAttribute('data-variant', 'kc');
    await expect(html).toHaveAttribute('data-theme', 'bears');
    const accent = () => page.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--ds-color-accent').trim());
    await expect.poll(accent).not.toBe('#c83803');
    expect(fetched).toEqual(['KC']);
    // The menu follows the team (decision 0021).
    const menu = page.getByRole('navigation', { name: 'Site menu' });
    await expect(menu.getByRole('link', { name: 'Stats' })).toHaveAttribute('href', '/stats/KC');
    await expect(menu.getByRole('link', { name: 'Injuries' })).toHaveAttribute('href', '/injuries#kc');
    await expect(menu.getByRole('link', { name: 'Schedule' })).toHaveAttribute('href', '/?arm=a&team=KC&view=schedule');
    await expect(page.getByRole('button', { name: 'Chiefs Super Bowl' })).toBeVisible();
    await expect(page.locator('.explain')).toContainText("move the Chiefs' chance of winning the Super Bowl");
    // The NFC North goal is for NFC North teams only.
    await expect(page.getByRole('button', { name: 'NFC North' })).toHaveCount(0);
    await expect(page.locator('dt', { hasText: 'All four NFC North teams' })).toHaveCount(0);
    // Every team's guide takes feedback; its views and feedback name the team, so
    // each team's results stay apart from the Bears' A/B test.
    await expect(page.locator('li.game').first()).toBeVisible();
    await page.locator('li.game').first().locator('details.why-disclosure > summary').click();
    await expect(feedback(page).first()).toBeVisible();
    await expect.poll(() => events.length).toBe(2);
    expect(events[1]).toMatchObject({ kind: 'exposure', tab: 'super_bowl', team: 'KC' });
    await feedback(page).first().getByRole('button', { name: /^Disagree\?/ }).click();
    await expect(page.locator('.privacy')).toBeVisible();
    await page.getByLabel('Why? What did we get wrong?').fill('Too low');
    await page.getByRole('button', { name: 'Send' }).click();
    await expect.poll(() => events.length).toBe(3);
    expect(events[2]).toMatchObject({ kind: 'feedback', vote: 'no', note: 'Too low', team: 'KC' });
    await page.getByRole('button', { name: 'Make the playoffs' }).click();
    await expect(page.locator('.explain')).toContainText("move the Chiefs' chance of making the playoffs");
    await info.attach('chiefs', { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });
    await expect.poll(() => events.length).toBe(4);
    expect(events[3]).toMatchObject({ kind: 'exposure', tab: 'playoffs', team: 'KC' });
    // The Bears' own events name no team, as before.
    expect(events[0]).not.toHaveProperty('team');

    // The link opens on the team, but a visit without it always opens on
    // the Bears (Jim, 2026-12-05), and nothing about the pick is stored.
    await page.reload();
    await expect(page.locator('.bears h2')).toContainText('Kansas City Chiefs');
    await page.goto('/?arm=a');
    await expect(page.locator('.bears h2')).toContainText('Chicago Bears');
    await expect(picker(page)).toHaveValue('CHI');
    expect(await page.evaluate(() => localStorage.getItem('bear_down.team'))).toBeNull();
    await page.goto('/?team=KC');
    await expect(page.locator('.bears h2')).toContainText('Kansas City Chiefs');

    // Back to the Bears: no team in the link, and feedback comes back.
    await picker(page).selectOption({ label: 'Chicago Bears' });
    await expect(page.locator('.bears h2')).toContainText('Chicago Bears');
    await expect(page).toHaveURL(/\/$/);
    await expect(page.locator('html')).not.toHaveAttribute('data-variant', /.*/);
    await expect(page.locator('li.game .disagree[role="group"]').first()).toBeAttached();
    await expect(page.getByRole('button', { name: 'Bears Super Bowl' })).toBeVisible();
  });

  test('a shared link opens on its team, and an NFC North team keeps that goal', async ({ page }) => {
    await stubTelemetry(page);
    const fetched = await stubTeams(page);
    await page.goto('/?team=det');
    await expect(page.locator('.bears h2')).toContainText('Detroit Lions');
    expect(fetched).toEqual(['DET']);
    await expect(picker(page)).toHaveValue('DET');
    await page.getByRole('button', { name: 'NFC North' }).click();
    await expect(page.locator('.explain')).toContainText('Bears, Lions, Packers and Vikings');
    await expect(page.locator('dt', { hasText: 'All four NFC North teams' })).toBeVisible();
    // Switching to a team outside the NFC North falls back to the Super Bowl goal.
    await picker(page).selectOption({ label: 'Buffalo Bills' });
    await expect(page.locator('.bears h2')).toContainText('Buffalo Bills');
    await expect(page.getByRole('button', { name: 'Bills Super Bowl' })).toHaveAttribute('aria-pressed', 'true');
  });

  test('an unknown team in the link shows the Bears', async ({ page }) => {
    await stubTelemetry(page);
    const fetched = await stubTeams(page);
    await page.goto('/?team=XYZ');
    await expect(page.locator('.bears h2')).toContainText('Chicago Bears');
    expect(fetched).toEqual([]);
  });

  test('every team has past weeks, each its own', { tag: '@req:BEAR-014' }, async ({ page }) => {
    await stubTelemetry(page);
    await stubTeams(page);
    await page.route('**/archive/index.json', (route) =>
      route.fulfill({ json: { weeks: [{ season: 2026, week: 11 }] } }),
    );
    // The Bears' past weeks stay at the top of archive/, every other
    // team's are in archive/teams/<team>/ (decision 0011).
    const pastFetched: string[] = [];
    await page.route(/\/archive\/(?:teams\/([A-Z]+)\/)?2026-week-11\.json$/, (route) => {
      const team = /\/archive\/(?:teams\/([A-Z]+)\/)?2026-week-11\.json$/.exec(route.request().url())?.[1] ?? 'CHI';
      pastFetched.push(team);
      return route.fulfill({ json: { ...guideFor(team), week: 11, round: null } });
    });
    await page.goto('/');
    await picker(page).selectOption({ label: 'Green Bay Packers' });
    await expect(page.locator('.bears h2')).toContainText('Green Bay Packers');
    const weeks = page.getByLabel('See what the guide says about an earlier week');
    await weeks.selectOption({ label: 'Week 11, 2026 season' });
    await expect(page.getByRole('note')).toContainText("You're looking at Week 11, 2026 season");
    await expect(page.locator('.bears h2')).toContainText('Green Bay Packers');
    await expect(page.locator('.bears .week')).toHaveText('Week 11, 2026 season');
    // Picking a team goes back to this week; the Bears' past week is theirs.
    await picker(page).selectOption({ label: 'Chicago Bears' });
    await expect(page.locator('.bears h2')).toContainText('Chicago Bears');
    await expect(page.getByRole('note')).toHaveCount(0);
    await weeks.selectOption({ label: 'Week 11, 2026 season' });
    await expect(page.locator('.bears .week')).toHaveText('Week 11, 2026 season');
    expect(pastFetched).toEqual(['GB', 'CHI']);
  });
});

test('a team saved by an older version of the page no longer opens', { tag: '@req:BEAR-012' }, async ({ page }) => {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.addInitScript(() => {
    if (!sessionStorage.getItem('seeded')) {
      localStorage.setItem('bear_down.team', 'GB');
      sessionStorage.setItem('seeded', '1');
    }
  });
  await page.goto('/?arm=a');
  await expect(page.locator('.bears h2')).toContainText('Chicago Bears');
  await expect.poll(() => page.evaluate(() => localStorage.getItem('bear_down.team'))).toBeNull();
});

test('a star makes the page open on that team, and taking it off goes back to the Bears', { tag: '@req:BEAR-012' }, async ({ page }) => {
  await page.route('**/jimhillr-telemetry.*/event', (route) =>
    route.fulfill({ status: 202, headers: { 'access-control-allow-origin': '*' } }),
  );
  await page.route(/\/teams\/([A-Z]+)\.json$/, async (route) => {
    const team = /teams\/([A-Z]+)\.json$/.exec(route.request().url())?.[1] ?? '';
    const guide = await (await page.request.get('/rooting.json')).json();
    return route.fulfill({ json: { ...guide, team } });
  });
  const heading = page.locator('.bears h2');
  const star = page.locator('button.team-star');
  await page.goto('/?arm=a');
  await page.getByLabel('Your team').selectOption({ label: 'Green Bay Packers' });
  await expect(heading).toContainText('Green Bay Packers');
  await expect(star).toHaveAttribute('aria-pressed', 'false');
  await expect(star).toHaveAccessibleName('Always open on the Packers');

  // Browsing alone doesn't stick.
  await page.goto('/?arm=a');
  await expect(heading).toContainText('Chicago Bears');

  // A star does.
  await page.getByLabel('Your team').selectOption({ label: 'Green Bay Packers' });
  await star.click();
  await expect(star).toHaveAttribute('aria-pressed', 'true');
  await expect(star).toHaveAccessibleName('Stop opening on the Packers');
  await page.goto('/?arm=a');
  await expect(heading).toContainText('Green Bay Packers');
  // A link that names a team still wins.
  await page.goto('/?arm=a&team=KC');
  await expect(heading).toContainText('Kansas City Chiefs');
  await expect(star).toHaveAttribute('aria-pressed', 'false');

  // Taking the star off goes back to the Bears.
  await page.goto('/?arm=a');
  await expect(heading).toContainText('Green Bay Packers');
  await star.click();
  await expect(star).toHaveAttribute('aria-pressed', 'false');
  await page.goto('/?arm=a');
  await expect(heading).toContainText('Chicago Bears');
});

test.describe('Rallying cries', { tag: '@req:BEAR-012' }, () => {
  test("the heading and tab title are the picked team's cry; the Bears keep Bear Down", async ({ page }) => {
    await stubTelemetry(page);
    await stubTeams(page);
    const heading = page.getByRole('heading', { level: 1 });
    await page.goto('/?arm=a&team=CIN');
    await expect(heading).toHaveText('Who Dey');
    await expect(page).toHaveTitle('Who Dey: which NFL games to root for this week');

    await picker(page).selectOption({ label: 'Los Angeles Rams' });
    await expect(heading).toHaveText('Whose House? Rams House!');
    await expect(page).toHaveTitle('Whose House? Rams House! Which NFL games to root for this week');

    await picker(page).selectOption({ label: 'Chicago Bears' });
    await expect(heading).toHaveText('Bear Down');
    await expect(page).toHaveTitle('Bear Down: which NFL games to root for this week');
  });
});
