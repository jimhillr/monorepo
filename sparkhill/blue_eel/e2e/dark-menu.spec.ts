import AxeBuilder from '@axe-core/playwright';
import { signInAsExpert } from './expert';
import { goToView, openLeftBar } from './settings-panel';
import { expect, test, type Page } from './csp';

/**
 * The words on the pages that follow a device's dark mode (`on_design_system`
 * in src/main.rs), and in the left bar beside them, read against what is
 * behind them (WCAG 1.4.3), in both schemes: as a rail on a wide screen, and
 * in the menu drawer on a phone (the Mobile Chrome project).
 */

/** Fails on any words axe finds too faint, on the page and in the left bar. */
async function expectReadable(page: Page, screen: string): Promise<void> {
  // The design system's sheets are linked once the app has drawn.
  await expect(page.locator('html')).toHaveAttribute('data-blueeel-look', 'design-system');
  await expect(page.locator('main#content')).toBeVisible();
  await expectContrast(page, screen);
  await openLeftBar(page);
  await expectContrast(page, `${screen}, left bar`);
  const drawer = page.getByRole('dialog', { name: 'Menu' });
  if (await drawer.isVisible()) {
    await page.keyboard.press('Escape');
    await expect(drawer).toBeHidden();
  }
}

async function expectContrast(page: Page, screen: string): Promise<void> {
  const { violations } = await new AxeBuilder({ page }).withRules(['color-contrast']).analyze();
  const faint = violations.flatMap((v) => v.nodes.map((n) => `${n.target.join(' ')}: ${n.failureSummary ?? ''}`));
  expect.soft(faint, screen).toEqual([]);
}

for (const colorScheme of ['dark', 'light'] as const) {
  test(`the left bar and the pages on the design system read in ${colorScheme} mode @req:SPRK-007 @eval:left-bar-reads-in-the-dark`, async ({ page }) => {
    await page.emulateMedia({ colorScheme });
    for (const [path, heading] of [
      ['/ask', 'Get help with Blue Eel'],
      ['/send-feedback', 'Tell Blue Eel what you think'],
      ['/account', 'Your account'],
      [`/support/${'0'.repeat(32)}#${'0'.repeat(32)}`, 'Your question to Blue Eel'],
      // A sign-in that didn't finish (e2e/sign-in-stopped.spec.ts).
      ['/?state=not-ours&error=server_error', /./],
    ] as [string, string | RegExp][]) {
      await page.goto(path);
      await expect(page.getByRole('heading', { level: 1, name: heading }).first()).toBeVisible();
      await expectReadable(page, path);
    }

    // The admin's left bar has every view, headings and counts of what is new.
    await page.goto('/');
    await signInAsExpert(page, { admin: true });
    for (const [view, heading] of [
      [/^Inbox/, 'Inbox'],
      [/^Experts/, 'People and access'],
      [/^Flags/, 'Flags'],
      [/^Agent access/, 'Agent access'],
      [/^Support/, 'Support inbox'],
      [/^People's feedback/, "People's feedback"],
      [/^Questions/, 'Questions'],
      [/^Learners shared with me/, 'Learners shared with me'],
      [/^Tracings/, 'Tracings'],
      [/^Feedback/, 'Feedback'],
      [/^Letters/, 'Letters'],
      [/^Contact sheets/, 'Contact sheets'],
      [/^Setup links/, 'Setup links'],
      [/^Practice lab/, 'Practice lab'],
    ] as [RegExp, string][]) {
      await goToView(page, view);
      await expect(page.getByRole('heading', { level: 1, name: heading })).toBeVisible();
      await expect(page.getByRole('status').filter({ hasText: /^Loading/ })).toHaveCount(0);
      await expectReadable(page, heading);
    }

    await page.locator('.actor-chip').click();
    await page.getByRole('link', { name: 'Your account' }).click();
    await expect(page.getByRole('heading', { level: 1, name: 'Your account' })).toBeVisible();
    await expectReadable(page, 'Your account, signed in');
  });
}
