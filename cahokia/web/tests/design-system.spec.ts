import { expect } from '@playwright/test';
import { test } from './app';
import AxeBuilder from '@axe-core/playwright';
import { readFileSync } from 'fs';
import { join } from 'path';

/**
 * Cahokia in every design system combination: five themes, light and
 * dark, standard and accessible (20 in all). Each loads every main page,
 * one test per page, with the reader's saved choice and runs axe for WCAG 2
 * A and AA, plus AAA contrast (7:1) in accessible mode, and for the landmarks
 * a screen reader jumps between (WEB-204 in standards/docs/web.md).
 *
 * The themes come from design_system/dist/tokens.json, so a new theme is
 * tested without editing this file. Runs in desktop Chromium only: the other
 * browsers run the rest of the suite.
 *
 * Before running these tests, start the Dioxus dev server:
 *   mise run dev
 */

const tokens = JSON.parse(
  readFileSync(join(__dirname, '../../../design_system/dist/tokens.json'), 'utf8'),
);
const themes: string[] = tokens.$extensions.design_system.themes;
const schemes = ['light', 'dark'];
const LANDMARKS = ['landmark-one-main', 'landmark-unique', 'region'];
const pages = ['/', '/about', '/history', '/explore', '/family-tree'];

test.describe('Design system themes', () => {
  test.beforeEach(({}, testInfo) => {
    test.skip(testInfo.project.name !== 'chromium', 'runs in desktop Chromium only');
  });

  for (const theme of themes) {
    for (const scheme of schemes) {
      for (const a11y of ['off', 'on']) {
        const name = `${theme} ${scheme}${a11y === 'on' ? ' accessible' : ''}`;
        // One test per page, so each stays well inside the test timeout:
        // all five pages with axe in one test outran CI's 60s budget.
        for (const path of pages) {
          test(`${name} ${path} has no accessibility violations`, async ({ page }) => {
            await page.addInitScript((choice) => {
              window.localStorage.setItem('ds-theme', JSON.stringify(choice));
            }, { theme, scheme, a11y });

            await page.goto(path);
            await page.waitForLoadState('networkidle');

            const html = page.locator('html');
            await expect(html).toHaveAttribute('data-theme', theme);
            await expect(html).toHaveAttribute('data-scheme', scheme);
            await expect(html).toHaveAttribute('data-a11y', a11y);

            const aa = await new AxeBuilder({ page })
              .withTags(['wcag2a', 'wcag2aa'])
              .analyze();
            expect(aa.violations, `${name} ${path}`).toEqual([]);

            const landmarks = await new AxeBuilder({ page }).withRules(LANDMARKS).analyze();
            expect(landmarks.violations, `${name} ${path} (landmarks)`).toEqual([]);

            if (a11y === 'on') {
              const aaa = await new AxeBuilder({ page })
                .withRules(['color-contrast-enhanced'])
                .analyze();
              expect(aaa.violations, `${name} ${path} (AAA contrast)`).toEqual([]);
            }
          });
        }
      }
    }
  }

  test('the open menu has no accessibility violations', async ({ page }) => {
    await page.goto('/');
    await page.getByRole('button', { name: 'Menu' }).click();
    // Wait for the panel to finish sliding in.
    await expect(page.locator('#sidebar')).toBeInViewport({ ratio: 1 });
    const found = await new AxeBuilder({ page }).include('#sidebar').analyze();
    expect(found.violations).toEqual([]);
  });

  for (const scheme of schemes) {
    test(`the sign-in icon can be seen in every ${scheme} theme`, async ({ page }) => {
      await page.goto('/');
      const button = page.locator('#navbar .ds-account-sign-in');
      await expect(button).toBeVisible();
      for (const theme of themes) {
        const ratio = await page.evaluate(
          ([t, s]) => {
            const root = document.documentElement;
            root.dataset.theme = t;
            root.dataset.scheme = s;
            const luminance = (color: string) => {
              const canvas = document.createElement('canvas').getContext('2d')!;
              canvas.fillStyle = color;
              canvas.fillRect(0, 0, 1, 1);
              const [r, g, b] = [...canvas.getImageData(0, 0, 1, 1).data].map((v) => {
                const c = v / 255;
                return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
              });
              return 0.2126 * r + 0.7152 * g + 0.0722 * b;
            };
            const style = (selector: string) =>
              getComputedStyle(document.querySelector(selector)!);
            const behind = style('#navbar .ds-account-sign-in').backgroundColor;
            const ground =
              behind === 'rgba(0, 0, 0, 0)' ? style('#navbar').backgroundColor : behind;
            const a = luminance(style('#navbar .ds-avatar .ds-icon').stroke);
            const b = luminance(ground);
            return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
          },
          [theme, scheme],
        );
        // WCAG 1.4.11: an icon needs 3:1. It was 1.1:1.
        expect(ratio, theme).toBeGreaterThanOrEqual(3);
      }
    });
  }

  test('the appearance picker changes and saves the theme', async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
    const html = page.locator('html');
    await expect(html).toHaveAttribute('data-theme', 'earthy');

    await page.locator('.sidebar-toggle').click();
    const picker = page.locator('.ds-theme-picker');
    await picker.getByLabel('Theme').selectOption('gamey');
    await picker.getByLabel('Colors').selectOption('dark');
    await expect(html).toHaveAttribute('data-theme', 'gamey');
    await expect(html).toHaveAttribute('data-scheme', 'dark');

    await page.reload();
    await page.waitForLoadState('networkidle');
    await expect(html).toHaveAttribute('data-theme', 'gamey');
    await expect(html).toHaveAttribute('data-scheme', 'dark');
  });
});
