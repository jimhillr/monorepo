import { chromium, type FullConfig } from '@playwright/test';

/**
 * Waits until the dev server serves a fully loaded page before any test
 * runs: `dx serve` answers before its first build has finished.
 */
export default async function globalSetup(config: FullConfig): Promise<void> {
  const baseURL = config.projects[0].use.baseURL;
  const browser = await chromium.launch({
    executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined,
  });
  try {
    const page = await browser.newPage();
    // Never the real sign-in or the live service.
    await page.route('https://**', (route) => route.abort());
    await page.goto(`${baseURL}/admin`, { timeout: 600 * 1000 });
    await page.locator('main').waitFor({ timeout: 600 * 1000 });
  } finally {
    await browser.close();
  }
}
