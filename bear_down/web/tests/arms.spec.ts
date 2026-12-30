import { test, expect, consent, COUNTED, stubFans, type Page } from './app';

/**
 * The A/B test of the "doesn't matter" line (fan feedback plan, step 4).
 * Arm A uses the published 0.05-point line, arm B 0.02 points. The
 * route exposures go to is stubbed.
 * What the page shows in the other cases is checked on the pretend device
 * (`src/screens.rs`, E2E-001); these need the browser.
 */
for (const arm of ['a', 'b']) {
  test(
    `arm ${arm} shows its verdicts and reports one exposure`,
    { tag: ['@req:BEAR-001', '@req:BEAR-008', '@smoke'] },
    async ({ page }, info) => {
      await consent(page, ['experiment', 'measurement']);
      const events = await stubFans(page);
      await page.goto(`/?arm=${arm}`);
      await expect(page.locator('li.game').first()).toBeVisible();
      await expect(page.locator('li.game .root').first()).toBeVisible();
      // The footer's one line; what it was computed from opens from the time.
      const updated = page.locator('.footer-more > summary');
      await expect(updated).toHaveText(/^Updated [A-Z][a-z]{2}, [A-Z][a-z]{2} \d{1,2} · \d{1,2}:\d{2} [AP]M ET$/);
      await updated.click();
      await expect(page.getByText(/^From \d+ simulated seasons\.$/)).toBeVisible();
      await expect(
        page.getByText(/^(Latest game included: .+ \(\d{4}-\d{2}-\d{2}\)\.|No games of this season are included yet\.)$/),
      ).toBeVisible();
      await expect.poll(() => events.filter((e) => e.kind === 'exposure').length, COUNTED).toBe(1);
      expect(events[0]).toMatchObject({ kind: 'exposure', arm, team: 'CHI' });
      expect(events[0]).not.toHaveProperty('tab');
      // UAT: what each arm sees, in the PR's report.
      await info.attach(`arm-${arm}`, { body: await page.screenshot({ fullPage: true }), contentType: 'image/png' });

      // Coming back in the same visit isn't counted again.
      await page.reload();
      await expect(page.locator('li.game').first()).toBeVisible();
      const kept = await page.evaluate(() => Object.keys(sessionStorage).filter((k) => k.startsWith('bear_down.seen.')));
      expect(kept).toHaveLength(1);
      expect(events.filter((e) => e.kind === 'exposure')).toHaveLength(1);
    },
  );
}

test('without ?arm= the arm comes from the id kept in this browser', async ({ page }) => {
  await consent(page, ['experiment', 'measurement']);
  await page.addInitScript(() => {
    if (!localStorage.getItem('bear_down.ab_id')) localStorage.setItem('bear_down.ab_id', '00000000000ab');
  });
  const events = await stubFans(page);
  await page.goto('/');
  await expect.poll(() => events.length, COUNTED).toBe(1);
  expect(events[0]).toMatchObject({ kind: 'exposure', arm: 'b' });
});

test('without consent the page keeps no id and reports no exposure', { tag: '@smoke' }, async ({ page }) => {
  // An id kept before consent was asked for is deleted. It is put there
  // once, in the page itself: the live site's Turnstile opens blank frames
  // of the same origin, and a script that ran in each of those put the id
  // back after the page had deleted it.
  await page.addInitScript(() => {
    if (window === window.top && window.name !== 'seeded') {
      window.name = 'seeded';
      localStorage.setItem('bear_down.ab_id', '00000000000ab');
    }
  });
  const events = await stubFans(page);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).toBeNull();
  // No mark that Picks was opened. The tab's last scores and odds
  // (`bear_down.scores`, `bear_down.odds`) need no consent, hold nothing
  // about the visitor and are never sent (docs/privacy.toml); on the live
  // site they can be there by now.
  expect(await page.evaluate(() => Object.keys(sessionStorage).filter((k) => k.startsWith('bear_down.seen')))).toEqual([]);
  // And nothing else is kept that the privacy page doesn't list as needing no consent.
  const kept = await page.evaluate(() => [...Object.keys(sessionStorage), ...Object.keys(localStorage)].filter((k) => k.startsWith('bear_down.')));
  expect(kept.filter((k) => !/^bear_down\.(scores|odds|pass)$/.test(k))).toEqual([]);
  expect(events.filter((e) => e.kind === 'exposure')).toHaveLength(0);
});

test('consent to experiments alone keeps the id but reports no exposure', async ({ page }) => {
  await consent(page, ['experiment']);
  const events = await stubFans(page);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  await expect.poll(() => page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).toMatch(/^[0-9a-f]{13}$/);
  expect(events.filter((e) => e.kind === 'exposure')).toHaveLength(0);
});

test('Global Privacy Control counts as refusing consent', async ({ page }) => {
  await consent(page, ['experiment', 'measurement']);
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true });
  });
  const events = await stubFans(page);
  await page.goto('/');
  await expect(page.locator('li.game').first()).toBeVisible();
  expect(await page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).toBeNull();
  expect(events.filter((e) => e.kind === 'exposure')).toHaveLength(0);
});

/** What each game's card says: the pick or why there is none. */
const verdicts = (page: Page) => page.locator('li.game .root').allTextContents();

for (const answer of ['no answer yet', 'Reject'] as const) {
  test.describe(`with ${answer}`, () => {
    // The visitor meets the consent banner instead of having said no before.
    test.use({ freshVisit: true });

    test('every load shows version A, the published verdicts', { tag: '@req:BEAR-005' }, async ({ page }) => {
      // Before the sample week's games, while every card has a verdict.
      await page.clock.setFixedTime(new Date('2026-11-24T12:00:00-05:00'));
      // A draw that would land in arm B, if the page drew one.
      await page.addInitScript(() => {
        Math.random = () => 0.5 + 2 ** -52;
      });
      await stubFans(page);
      await page.goto('/?arm=b');
      const versionB = await verdicts(page);
      await page.goto('/?arm=a');
      const versionA = await verdicts(page);
      expect(versionA.length).toBeGreaterThan(0);
      expect(versionB).not.toEqual(versionA);

      await page.goto('/');
      const banner = page.getByRole('region', { name: 'Your consent' });
      await expect(banner).toBeVisible();
      expect(await verdicts(page)).toEqual(versionA);
      if (answer === 'Reject') {
        await banner.getByRole('button', { name: 'Reject', exact: true }).click();
        await expect(banner).toBeHidden();
        expect(await verdicts(page)).toEqual(versionA);
      }
      for (let load = 0; load < 2; load++) {
        await page.reload();
        expect(await verdicts(page)).toEqual(versionA);
      }
      expect(await page.evaluate(() => localStorage.getItem('bear_down.ab_id'))).toBeNull();
    });
  });
}
