import AxeBuilder from '@axe-core/playwright';
import { expect, type Page } from '@playwright/test';
import { test } from './app';
import { createServer, get } from 'http';
import type { AddressInfo } from 'net';
import { answered, ANSWER_NAME, FIRST_VISIT } from './consent';
import { pageReady } from './nav';

/**
 * Session replay (repo decision 0001) runs only for visitors who agree to it
 * (design_system decision 0001): a first visit asks, nothing of PostHog's
 * loads or is stored before a yes, and saying no later stops it.
 */
test.use({ storageState: FIRST_VISIT });

const banner = (page: Page) => page.getByRole('region', { name: 'Your consent' });
const press = (page: Page, name: string) =>
  banner(page).getByRole('button', { name, exact: true }).click();
const savedAnswer = (page: Page) =>
  page.evaluate((key) => JSON.parse(localStorage.getItem(key) ?? 'null'), ANSWER_NAME);
const posthogKeys = (page: Page) =>
  page.evaluate(() =>
    [...Object.keys(localStorage), ...Object.keys(sessionStorage)].filter((key) => key.startsWith('ph_')),
  );

/** Opens the footer's Privacy choices and saves with replay on or off. */
async function choose(page: Page, replay: boolean): Promise<void> {
  await page.getByText('Privacy choices', { exact: true }).click();
  const panel = page.getByRole('region', { name: 'Privacy choices' });
  await panel.getByRole('checkbox').setChecked(replay);
  await panel.getByRole('button', { name: 'Save choices' }).click();
  await expect(panel.getByRole('status')).toHaveText('Saved.');
}

test.describe('The privacy question', () => {
  test('a first visit asks, and works before any answer', { tag: '@smoke' }, async ({ page }) => {
    await page.goto('/');
    await pageReady(page);
    for (const name of ['Accept', 'Reject', 'Choose']) {
      await expect(banner(page).getByRole('button', { name, exact: true })).toBeVisible();
    }
    await page.locator('.recipe-card a').click();
    await expect(page).toHaveURL(/\/recipe\/\d+$/);
    await expect(banner(page)).toBeVisible();
    expect(await savedAnswer(page)).toBeNull();
    expect(await posthogKeys(page)).toEqual([]);
  });

  test('a no is kept, and the page does not ask again', async ({ page }) => {
    await page.goto('/');
    await press(page, 'Reject');
    await expect(banner(page)).toBeHidden();
    expect(await savedAnswer(page)).toMatchObject({ granted: [] });
    await page.reload();
    await pageReady(page);
    await expect(page.locator('#header')).toBeVisible();
    await expect(banner(page)).toBeHidden();
  });

  test('the Privacy link in the footer opens the Privacy page', { tag: '@smoke' }, async ({ page }) => {
    await page.goto('/recipe/1');
    await press(page, 'Reject');
    await page.getByRole('contentinfo').getByRole('link', { name: 'Privacy', exact: true }).click();
    await expect(page.getByRole('heading', { name: 'Privacy at Cookbook' })).toBeVisible();
    await expect(page.locator('.privacy-page')).toContainText('PostHog, in the United States');
  });

  test('the banner, the choices and the Privacy page meet WCAG 2.2 AA', async ({ page }) => {
    await page.goto('/privacy');
    await press(page, 'Choose');
    await page.getByText('Privacy choices', { exact: true }).last().click();
    await expect(page.getByRole('region', { name: 'Privacy choices' })).toBeVisible();
    const { violations } = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21aa', 'wcag22aa'])
      .analyze();
    expect(violations).toEqual([]);
  });

  test('on a phone the Privacy page scrolls its lists, not itself', async ({ page }) => {
    await page.setViewportSize({ width: 375, height: 667 });
    await page.goto('/privacy');
    await expect(page.locator('.privacy-page table').first()).toBeVisible();
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow).toBeLessThanOrEqual(0);
  });

  test('the question stays off a printed page', async ({ page }) => {
    await page.goto('/book');
    await expect(banner(page)).toBeVisible();
    await page.emulateMedia({ media: 'print' });
    await expect(banner(page)).toBeHidden();
  });
});

/**
 * The real app from the dev server, shown as the production host to a
 * browser that looks like a visitor's. No request leaves the browser for
 * PostHog: a stand-in script answers, keeps the keys PostHog would and
 * records what it is told.
 */
test.describe('On the production host', () => {
  const PRODUCTION = 'http://cookbook.jimhillr.com';
  const LOADER = 'https://us-assets.i.posthog.com/static/array.js';
  const STAND_IN = `window.posthog = {
    calls: [],
    init(project) {
      this.__loaded = true;
      this.calls.push('init');
      localStorage.setItem('ph_' + project + '_posthog', 'made-up');
      sessionStorage.setItem('ph_' + project + '_window_id', 'made-up');
    },
    stopSessionRecording() { this.calls.push('stop'); },
    set_config(config) {
      this.calls.push(config.before_send({}) === null && config.disable_persistence ? 'silence' : 'config');
    },
  };`;
  const calls = (page: Page) =>
    page.evaluate(() => (window as unknown as { posthog?: { calls: string[] } }).posthog?.calls ?? []);

  test.use({
    userAgent: 'Mozilla/5.0 (a visitor)',
    // The browser asks this proxy for PRODUCTION and gets the dev server's
    // app. Any other host is refused, so nothing leaves the machine.
    proxy: async ({ baseURL }, use) => {
      const server = createServer((request, response) => {
        const url = new URL(request.url ?? '/', PRODUCTION);
        if (url.origin !== PRODUCTION) return response.writeHead(403).end();
        get(`${baseURL}${url.pathname}`, (answer) => {
          // dx serve sends no content type for its index.html fallback.
          response.writeHead(answer.statusCode ?? 502, { 'content-type': 'text/html', ...answer.headers });
          answer.pipe(response);
        }).on('error', () => response.writeHead(502).end());
      });
      server.on('connect', (_request, socket) => socket.destroy());
      await new Promise<void>((ready) => server.listen(0, '127.0.0.1', ready));
      await use({ server: `http://127.0.0.1:${(server.address() as AddressInfo).port}` });
      server.closeAllConnections();
      server.close();
    },
  });
  test.skip(!!process.env.BASE_URL, 'a live site is never sent made-up visitors');

  /** Looks like a visitor; returns the PostHog addresses the page asks for. */
  async function visitor(page: Page): Promise<string[]> {
    const asked: string[] = [];
    await page.context().addInitScript(() => {
      Object.defineProperty(Navigator.prototype, 'webdriver', { get: () => false });
    });
    await page.context().route(/^https:\/\/[a-z-]+\.i\.posthog\.com\//, (route) => {
      asked.push(route.request().url());
      return route.fulfill({
        contentType: 'text/javascript',
        headers: { 'access-control-allow-origin': '*' },
        body: STAND_IN,
      });
    });
    return asked;
  }

  test('PostHog loads only once the visitor accepts', async ({ page }) => {
    const asked = await visitor(page);
    await page.goto(PRODUCTION);
    await expect(banner(page)).toBeVisible();
    await page.locator('.recipe-card a').click();
    await expect(page).toHaveURL(/\/recipe\/\d+$/);
    expect(asked).toEqual([]);
    await press(page, 'Accept');
    await expect.poll(() => calls(page)).toEqual(['init']);
    expect(asked).toEqual([LOADER]);
    expect(await savedAnswer(page)).toMatchObject({ granted: ['replay'] });
  });

  test('PostHog never loads after a no', async ({ page }) => {
    const asked = await visitor(page);
    await page.goto(PRODUCTION);
    await press(page, 'Reject');
    await page.reload();
    await expect(page.locator('.recipe-card')).toBeVisible();
    await page.waitForTimeout(500);
    expect(asked).toEqual([]);
  });

  test('taking a yes back stops PostHog and removes its keys', async ({ page }) => {
    await visitor(page);
    await answered(page, ['replay']);
    await page.goto(PRODUCTION);
    await expect.poll(() => calls(page)).toEqual(['init']);
    expect(await posthogKeys(page)).toHaveLength(2);
    await choose(page, false);
    await expect.poll(() => calls(page)).toEqual(['init', 'stop', 'silence']);
    expect(await posthogKeys(page)).toEqual([]);
    await page.reload();
    await expect(page.locator('.recipe-card')).toBeVisible();
    await page.waitForTimeout(500);
    expect(await calls(page)).toEqual([]);
  });

  test('a no in one tab stops PostHog in another', async ({ page, context }) => {
    await visitor(page);
    await page.goto(PRODUCTION);
    await press(page, 'Accept');
    await expect.poll(() => calls(page)).toEqual(['init']);
    const other = await context.newPage();
    await other.goto(PRODUCTION);
    await choose(other, false);
    await expect.poll(() => calls(page)).toEqual(['init', 'stop', 'silence']);
  });

  test('Global Privacy Control is a no, and nobody is asked', async ({ page }) => {
    const asked = await visitor(page);
    await page.addInitScript(() => {
      Object.defineProperty(navigator, 'globalPrivacyControl', { get: () => true });
    });
    await answered(page, ['replay']);
    await page.goto(PRODUCTION);
    await expect(page.locator('.recipe-card')).toBeVisible();
    await expect(banner(page)).toBeHidden();
    await page.waitForTimeout(500);
    expect(asked).toEqual([]);
  });

  test('with a yes, PostHog stays off for someone who signed in here before', async ({ page }) => {
    // The app may sign them back in at any moment (auth_sdk decision 0011),
    // and no third-party script runs beside a token.
    const asked = await visitor(page);
    await answered(page, ['replay']);
    await page.addInitScript(() => localStorage.setItem('auth_signed_in_here', '1'));
    await page.goto(PRODUCTION);
    await expect(page.locator('#header')).toBeVisible();
    await page.waitForTimeout(500);
    expect(asked).toEqual([]);
  });

  for (const { path, loads } of [
    { path: '/', loads: true },
    { path: '/recipe/1', loads: true },
    { path: '/?utm_source=book', loads: true },
    { path: '/?code=made-up&state=made-up', loads: false },
    { path: '/?error=access_denied&state=made-up', loads: false },
    { path: '/curators', loads: false },
    { path: '/curators/', loads: false },
  ]) {
    test(`with a yes, PostHog ${loads ? 'loads' : 'stays off'} at ${path}`, async ({ page }) => {
      const asked = await visitor(page);
      await answered(page, ['replay']);
      await page.goto(`${PRODUCTION}${path}`);
      await expect(page.locator('#header')).toBeVisible();
      if (loads) {
        await expect.poll(() => asked).toEqual([LOADER]);
      } else {
        await page.waitForTimeout(500);
        expect(asked).toEqual([]);
      }
    });
  }
});
