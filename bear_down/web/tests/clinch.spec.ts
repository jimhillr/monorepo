import { test, expect } from './app';

// BEAR-024 (decision 0024): what is certain comes before any odds. The words
// and the markup are Rust tests (`src/screens/clinch.rs`); this checks that
// the page shows its guide's own section, above the odds, and nothing when
// the guide has none (early in a season, in the playoffs, the sample).
test('what is certain is above the odds', { tag: ['@smoke', '@req:BEAR-024'] }, async ({ page, request }) => {
  const guide = await (await request.get('/rooting.json')).json();
  await page.goto('/?arm=a');
  await expect(page.locator('.bears .odds').first()).toBeVisible();
  const goals: { title: string; value: string }[] = guide.clinch?.goals ?? [];
  const shown = page.locator('.bears .clinch-goal');
  await expect(shown).toHaveCount(goals.length);
  for (const [i, goal] of goals.entries()) {
    await expect(shown.nth(i)).toContainText(goal.title);
    await expect(shown.nth(i)).toContainText(goal.value);
  }
  if (goals.length > 0) {
    const certain = await page.locator('.bears .clinch').boundingBox();
    const odds = await page.locator('.bears .odds').first().boundingBox();
    expect(certain?.y ?? Infinity).toBeLessThan(odds?.y ?? 0);
  }
});
