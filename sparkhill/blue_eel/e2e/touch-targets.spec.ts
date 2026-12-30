import { expect, test, type Page } from './csp';
import { openPracticeNote, signInAsExpert } from './expert';

/**
 * Controls big enough for a child's finger, and a quick way past the left
 * bar by keyboard (SPRK-007): every button, field and the links in a
 * page's words are at least 44 px tall (the design system's touch size,
 * `--ds-target-min`), and Tab's first stop is Skip to content, which moves
 * focus to the page past the rail's links (WCAG 2.4.1). The 2026-12-19
 * live UX audit found Menu 40 px, Start 41 and Save 38. The runway bar's
 * strip is the one exception, small on purpose: a press lands in the top
 * 12 px, and runway.spec.ts checks it (design_system/docs/degradation.md).
 */

const MIN_TARGET = 44;

/** The pages and their controls the audit measured. */
const PAGES = [
  { path: '/', what: 'the landing page\'s buttons and links' },
  { path: '/grown-ups', what: 'What an account adds\' links' },
  { path: '/letter', what: 'the header and Start' },
  { path: '/settings', what: 'the Practice settings form' },
  { path: '/sign-in', what: 'the sign-in page and its privacy link' },
  { path: '/privacy', what: 'Privacy\'s links' },
  { path: '/help', what: 'Help\'s search field and links' },
  { path: '/money', what: 'Where the money goes\' link' },
];

/** The controls inside `within` that show and are under 44 px tall. */
async function smallControls(page: Page, within = '.shell'): Promise<string[]> {
  return page.evaluate(({ min, within }) => {
    const controls = document.querySelectorAll<HTMLElement>(
      ['button:not(.ds-runway-bar)', 'select', 'input:not([type="checkbox"]):not([type="radio"]):not([type="hidden"])', '.text-link'].map((control) => `${within} ${control}`).join(', '),
    );
    return Array.from(controls)
      .map((el) => ({ el, box: el.getBoundingClientRect() }))
      // Only what shows: the rail on a phone and the skip link are
      // out of sight.
      .filter(({ box }) => box.width > 0 && box.height > 0 && box.bottom > 0)
      .filter(({ box }) => box.height < min - 0.5)
      .map(({ el, box }) => `${el.tagName} "${(el.textContent || el.getAttribute('aria-label') || '').trim()}" ${box.height.toFixed(1)} px`);
  }, { min: MIN_TARGET, within });
}

/**
 * The fields inside `.shell` whose words are under 16 px. Safari on an
 * iPhone zooms the page in by itself when one is tapped, now that people
 * can zoom (SPRK-007), and leaves it zoomed.
 */
const smallFields = (page: Page) =>
  page.evaluate(() =>
    Array.from(document.querySelectorAll('.shell :is(select, textarea, input:not([type="checkbox"], [type="radio"], [type="hidden"], [type="range"], [type="file"]))'))
      .map((el) => ({ el, size: parseFloat(getComputedStyle(el).fontSize) }))
      .filter(({ size }) => size < 16)
      .map(({ el, size }) => `${el.tagName} "${el.getAttribute('aria-label') ?? el.getAttribute('name') ?? el.id}" ${size} px`),
  );

for (const screen of [
  { name: 'phone', width: 390, height: 844 },
  { name: 'desktop', width: 1280, height: 800 },
]) {
  for (const { path, what } of PAGES) {
    test(`${what} are big enough to tap on a ${screen.name} @req:SPRK-007`, async ({ page }) => {
      await page.setViewportSize({ width: screen.width, height: screen.height });
      await page.goto(path);
      await expect(page.locator('main#content')).toBeVisible();
      await expect(page.locator('.actor-chip')).toBeVisible();
      expect(await smallControls(page), 'controls under 44 px tall').toEqual([]);
      expect(await smallFields(page), 'fields an iPhone would zoom in on').toEqual([]);
    });
  }

  test(`Start here's buttons are big enough to tap on a ${screen.name} @req:SPRK-007`, async ({ page }) => {
    await page.setViewportSize({ width: screen.width, height: screen.height });
    await page.goto('/');
    await signInAsExpert(page);
    await expect(page.getByRole('button', { name: 'Hide Start here' })).toBeVisible();
    // Its own controls: the header's Menu in the experts' look is 44 px only on a touch screen.
    expect(await smallControls(page, 'main'), 'controls under 44 px tall').toEqual([]);
  });

  test(`an expert's note on the practice is big enough to tap on a ${screen.name} @req:SPRK-007`, async ({ page }) => {
    await page.setViewportSize({ width: screen.width, height: screen.height });
    await page.goto('/');
    await signInAsExpert(page);
    const box = await openPracticeNote(page);
    expect(await smallControls(page), 'controls under 44 px tall').toEqual([]);
    expect(await smallFields(page), 'fields an iPhone would zoom in on').toEqual([]);
    // The box fits the screen, with nothing cut off at its side.
    const edges = (await box.boundingBox())!;
    expect(edges.x).toBeGreaterThanOrEqual(0);
    expect(edges.x + edges.width).toBeLessThanOrEqual(screen.width);
  });
}

test('Skip to content is the first stop for Tab and jumps past the rail @req:SPRK-007', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.goto('/');
  await expect(page.locator('aside.rail')).toBeVisible();
  await page.keyboard.press('Tab');
  const skip = page.getByRole('link', { name: 'Skip to content' });
  await expect(skip).toBeFocused();
  await expect(skip).toBeInViewport();
  await page.keyboard.press('Enter');
  await expect(page.locator('main#content')).toBeFocused();
  // The address stays as it was, so the router sees no new page.
  expect(new URL(page.url()).hash).toBe('');
  // The next Tab reaches the page, not the rail.
  await page.keyboard.press('Tab');
  const inRail = await page.evaluate(() => !!document.activeElement?.closest('.rail'));
  expect(inRail, 'Tab went back into the rail').toBe(false);
});
