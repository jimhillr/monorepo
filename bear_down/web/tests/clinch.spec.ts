import { test, expect } from './app';

// BEAR-024 (decision 0024): what is certain comes before any odds. The words
// and the markup are Rust tests (`src/screens/clinch.rs`); this checks that
// the page shows its guide's own section, above the odds, and nothing when
// the guide has none (early in a season, in the playoffs, the sample).
test('what is certain is above the odds', { tag: ['@smoke', '@req:BEAR-024'] }, async ({ page, request }) => {
  const guide = await (await request.get('/rooting.json')).json();
  await page.goto('/?arm=a');
  // The odds are one closed line until a fan opens it.
  const estimates = page.locator('.bears .estimates');
  await expect(estimates.locator('summary')).toHaveText('Our estimates');
  await expect(estimates.locator('.odds')).toBeHidden();
  const goals: { title: string; value: string }[] = guide.clinch?.goals ?? [];
  const shown = page.locator('.bears .clinch-goal');
  await expect(shown).toHaveCount(goals.length);
  for (const [i, goal] of goals.entries()) {
    await expect(shown.nth(i)).toContainText(goal.title);
    await expect(shown.nth(i)).toContainText(goal.value);
  }
  if (goals.length > 0) {
    const certain = await page.locator('.bears .clinch').boundingBox();
    const odds = await estimates.boundingBox();
    expect(certain?.y ?? Infinity).toBeLessThan(odds?.y ?? 0);
  }
  await estimates.locator('summary').click();
  await expect(estimates.locator('.odds')).toContainText(/Win the Super Bowl\s*[<>]?\d/);
});
