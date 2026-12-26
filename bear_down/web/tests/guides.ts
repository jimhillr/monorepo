import { expect, type APIRequestContext, type Page } from '@playwright/test';

/**
 * Finding a guide with a pick to check. On stubbed data (no BASE_URL) the
 * served `/rooting.json` is a fixture with picks, and a test that finds none
 * fails. Against the deployed site the Bears guide can have no pick late in
 * a week (only games the Bears have no stake in are left), so a live run
 * falls back to the first other team whose guide has one, opened at
 * its own address. Only fetches: at most 32 small GETs (PERF-201).
 */
export const live = !!process.env.BASE_URL;

export const TEAMS = [
  'ARI', 'ATL', 'BAL', 'BUF', 'CAR', 'CHI', 'CIN', 'CLE', 'DAL', 'DEN', 'DET', 'GB', 'HOU', 'IND', 'JAX', 'KC',
  'LV', 'LAC', 'LA', 'MIA', 'MIN', 'NE', 'NO', 'NYG', 'NYJ', 'PHI', 'PIT', 'SF', 'SEA', 'TB', 'TEN', 'WAS',
];

export type SwingObject = { swing: number; root_for: string | null };
export type GuideGame = { id: string; home: string; champion: SwingObject; playoffs: SwingObject };
export type Guide = { generated_at: string; team: string; week?: number | null; games: GuideGame[]; clinch?: { helps?: { id: string; root_for: string }[] } | null };

/** A guide, the page that shows it, and whether it has a pick. */
export type Picked = { guide: Guide; path: string; picks: boolean };

const hasPick = (guide: Guide) => guide.games.some((g) => g.champion.root_for !== null);

/**
 * The Bears guide when it has a pick; otherwise, on a live run only, the
 * first other team's guide that has one, or the Bears guide with `picks`
 * false when no team has one (a stubbed run fails instead).
 */
export async function guideWithAPick(request: APIRequestContext, arm = 'a'): Promise<Picked> {
  const bears: Guide = await (await request.get('/rooting.json')).json();
  if (hasPick(bears) || !live) {
    expect(hasPick(bears), 'the stubbed guide has at least one pick to check').toBe(true);
    return { guide: bears, path: `/?arm=${arm}`, picks: true };
  }
  for (const team of TEAMS.filter((t) => t !== 'CHI')) {
    const response = await request.get(`/teams/${team}.json`);
    if (!response.ok()) continue;
    const guide: Guide = await response.json();
    if (hasPick(guide)) return { guide, path: `/teams/${team}?arm=${arm}`, picks: true };
  }
  return { guide: bears, path: `/?arm=${arm}`, picks: false };
}

/**
 * Ranks the Bears' games by the second goal on the page: Make the playoffs,
 * or NFC North once they are in for certain (BEAR-024).
 */
export async function pickAnotherRanking(page: Page): Promise<void> {
  const second = page.getByRole('group', { name: 'Rank games by' }).getByRole('button').nth(1);
  await second.click();
  await expect(second).toHaveAttribute('aria-pressed', 'true');
}
