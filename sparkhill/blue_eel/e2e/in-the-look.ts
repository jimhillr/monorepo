import AxeBuilder from '@axe-core/playwright';
import { expect, type Page } from '@playwright/test';

/**
 * The design system look (src/look.rs) put over a page as it is now, for
 * screens a test reaches by signing in: a reload, which a setup link needs,
 * signs the grown-up out.
 */

/** What `lookSheets` found: a learner's session, once it runs, hides the page it asks. */
let found: string[] = [];

/** The stylesheets the look links, from a page that always has it. */
async function lookSheets(page: Page): Promise<string[]> {
  if (found.length > 0) return found;
  const ask = await page.context().newPage();
  try {
    await ask.goto('/ask');
    const links = ask.locator('head link[data-blueeel-look]');
    await expect.poll(() => links.count()).toBeGreaterThan(3);
    found = await links.evaluateAll((all) => all.map((link) => (link as HTMLLinkElement).href));
    return found;
  } finally {
    await ask.close();
  }
}

/** Waits until every stylesheet is in and the colors it changed have settled: a button fades to its new one. */
async function settle(page: Page): Promise<void> {
  await page.waitForFunction(() =>
    Array.from(document.querySelectorAll<HTMLLinkElement>('link[rel="stylesheet"]')).every((link) => link.sheet),
  );
  await page.evaluate(async () => {
    // A fade starts with the first frame drawn in the new colors.
    await new Promise((drawn) => requestAnimationFrame(() => requestAnimationFrame(drawn)));
    const fades = document.getAnimations().filter((a) => a instanceof CSSTransition);
    await Promise.allSettled(fades.map((fade) => fade.finished));
  });
}

/** Fails on any words axe finds too faint (WCAG 1.4.3). */
export async function expectContrast(page: Page, screen: string): Promise<void> {
  await settle(page);
  const { violations } = await new AxeBuilder({ page }).withRules(['color-contrast']).analyze();
  const faint = violations.flatMap((v) => v.nodes.map((n) => `${n.target.join(' ')}: ${n.failureSummary ?? ''}`));
  expect.soft(faint, screen).toEqual([]);
}

/** Checks the page's words in the look, in light and in dark, then takes it off again. */
export async function expectReadableInLook(page: Page, screen: string): Promise<void> {
  const sheets = await lookSheets(page);
  await page.evaluate(async (hrefs) => {
    document.documentElement.setAttribute('data-theme', 'blueeel');
    document.documentElement.setAttribute('data-blueeel-look', 'design-system');
    await Promise.all(
      hrefs.map((href) => {
        const link = document.createElement('link');
        link.rel = 'stylesheet';
        link.href = href;
        link.dataset.test = 'in-the-look';
        const loaded = new Promise((done, fail) => {
          link.onload = done;
          link.onerror = () => fail(new Error(`${href} didn't load`));
        });
        document.head.append(link);
        return loaded;
      }),
    );
  }, sheets);
  for (const colorScheme of ['dark', 'light'] as const) {
    await page.emulateMedia({ colorScheme });
    await expectContrast(page, `${screen}, in the look, ${colorScheme}`);
  }
  await page.emulateMedia({ colorScheme: null });
  await page.evaluate(() => {
    document.documentElement.removeAttribute('data-theme');
    document.documentElement.removeAttribute('data-blueeel-look');
    document.querySelectorAll('head [data-test="in-the-look"]').forEach((link) => link.remove());
  });
}
