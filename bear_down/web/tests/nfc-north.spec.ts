import { test, expect } from './app';
import { live, type Guide, type GuideGame } from './guides';

/**
 * BEAR-009, NFC North mode (decision 0007): the NFC North tab reranks the
 * week's games by how much they move the chance that all four NFC North
 * teams reach the divisional round, and re-explains each pick for that
 * goal. The order and the reasons are the guide's own `nfc_north` swings.
 *
 * On stubbed data the Bears guide is the committed week, where the tab puts
 * Falcons at Vikings and Giants at Colts first, not the Super Bowl list's
 * Seahawks at 49ers. Against the deployed site it uses the first NFC North
 * team's guide that still offers the tab (at most four small GETs). The
 * clock is set to the start of the week so no pick is folded as played.
 */

type NorthGame = GuideGame & { gameday: string; nfc_north: { swing: number; root_for: string | null; why?: string[] } };
type NorthGuide = Guide & { round?: string | null; focus: { odds: { playoffs: number; champion: number } } };

const NFC_NORTH = ['CHI', 'DET', 'GB', 'MIN'];

/** The guide's games, biggest NFC North swing first; ties keep schedule order. */
function ranked(games: NorthGame[]): NorthGame[] {
  return [...games].sort((a, b) => Math.abs(b.nfc_north.swing) - Math.abs(a.nfc_north.swing));
}

/** Whether the page offers the NFC North tab for this guide, with games to rank. */
function offersTab(guide: NorthGuide): boolean {
  const eliminated = guide.focus.odds.playoffs <= 0 || (!!guide.round && guide.focus.odds.champion <= 0);
  const open = !guide.round || guide.round === 'wild_card';
  return open && !eliminated && guide.games.length > 0;
}

const hasPick = (guide: NorthGuide) => guide.games.some((g) => (g as NorthGame).nfc_north.root_for !== null);

test(
  'the NFC North tab reranks and re-explains the games for all four teams',
  { tag: ['@req:BEAR-009', '@smoke'] },
  async ({ page, request }) => {
    await page.route('**/api/{feedback,exposure,visit}', (route) =>
      route.fulfill({ status: 202 }),
    );
    // The first guide with an NFC North pick, else the first that offers
    // the tab at all (late in a week, when no game left moves the goal).
    let guide: NorthGuide | undefined;
    let path = '/?arm=a';
    for (const team of NFC_NORTH) {
      const response = await request.get(team === 'CHI' ? '/rooting.json' : `/teams/${team}.json`);
      if (!response.ok()) continue;
      const candidate: NorthGuide = await response.json();
      if (!offersTab(candidate)) continue;
      if (!guide || (hasPick(candidate) && !hasPick(guide))) {
        guide = candidate;
        path = team === 'CHI' ? '/?arm=a' : `/teams/${team}?arm=a`;
      }
      if (hasPick(guide) || !live) break;
    }
    // After the wild card round, or once all four are out, there is no tab.
    test.skip(live && !guide, 'No NFC North guide offers the NFC North tab this week.');
    if (!guide) throw new Error('the stubbed Bears guide should offer the NFC North tab');
    expect(live || hasPick(guide), 'the stubbed Bears guide has an NFC North pick').toBe(true);
    const games = guide.games as NorthGame[];
    // The start of the week's first gameday, US Eastern, so no game is
    // folded away as played and every pick is in the list.
    const first = games.map((g) => g.gameday).sort()[0];
    await page.clock.setFixedTime(new Date(`${first}T00:00:00-05:00`));
    await page.goto(path);

    const picks = page.locator('ol.picks > li.game');
    const ids = async () => picks.evaluateAll((cards) => cards.map((c) => c.getAttribute('data-game') ?? ''));
    const superBowl = await ids();

    const tab = page.getByRole('button', { name: 'NFC North' });
    await tab.click();
    await expect(tab).toHaveAttribute('aria-pressed', 'true');
    // The explanation names the four-team goal.
    await expect(page.locator('p.explain')).toHaveText(
      'The games that matter most to all four NFC North teams reaching the divisional round come first.',
    );
    // Every pick is one of the guide's NFC North picks, in its order.
    const expected = ranked(games).filter((g) => g.nfc_north.root_for !== null);
    await expect(picks).toHaveCount(expected.length);
    const north = await ids();
    expect(north).toEqual(expected.map((g) => g.id));
    // The rest fold under a line that names the goal too.
    if (expected.length < games.length) {
      await expect(page.locator('details.fold-quiet > summary')).toHaveText(/^\d+ games? that (?:doesn|don).t matter to the NFC North$/);
    }
    // The committed week reranks: the Super Bowl list leads with another game.
    if (!live) expect(north).not.toEqual(superBowl);

    // Each pick is re-explained for the NFC North goal: its swing in NFC
    // North odds, and the guide's own NFC North reasons.
    for (const id of north) {
      const game = games.find((g) => g.id === id);
      if (!game) throw new Error(`game ${id} is not in the guide`);
      const card = page.locator(`ol.picks > li.game[data-game="${id}"]`);
      await expect(card.locator('.impact').first()).toHaveText(/ NFC North odds$/);
      await expect(card.locator('.impact.secondary')).toHaveCount(0);
      // The card gives one reason and the rest are under it.
      const reasons = [
        ...(await card.locator('.reason').allTextContents()),
        ...(await card.locator('ul.why > li').allTextContents()),
      ];
      expect(reasons.sort()).toEqual([...(game.nfc_north.why ?? [])].sort());
    }
  },
);
