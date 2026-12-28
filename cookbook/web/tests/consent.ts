import type { Page } from '@playwright/test';
import { readFileSync } from 'fs';
import { join } from 'path';

/**
 * The visitor's answer to the consent banner (design_system decision 0001),
 * saved before a page loads. playwright.config.ts starts every test as a
 * visitor who has said no, so the banner, which floats over the foot of the
 * screen, never covers what a test clicks. Tests about the first visit use
 * `test.use({ storageState: FIRST_VISIT })`.
 */
export const ANSWER_NAME = 'jimhillr.consent.v1';

/** A browser that has never opened the site. */
export const FIRST_VISIT = { cookies: [], origins: [] };

/** The fingerprint of docs/privacy.toml's entries that ask first. */
function consentHash(): string {
  const source = readFileSync(join(__dirname, '../src/replay.rs'), 'utf8');
  const hash = /const CONSENT_HASH: &str = "([0-9a-f]{16})";/.exec(source)?.[1];
  if (!hash) throw new Error('CONSENT_HASH not found in src/replay.rs');
  return hash;
}

/** The saved answer granting `granted`, given at `at`. */
export const answerJson = (granted: string[], at = Date.now()) =>
  JSON.stringify({ hash: consentHash(), at, granted });

/** The storage of a visitor of `origin` who said no to everything. */
export const refused = (origin: string) => ({
  cookies: [],
  origins: [{ origin, localStorage: [{ name: ANSWER_NAME, value: answerJson([]) }] }],
});

/** Saves an answer granting `granted` before each page load that has none. */
export async function answered(page: Page, granted: string[]): Promise<void> {
  await page.addInitScript(
    ([key, value]) => {
      if (!localStorage.getItem(key)) localStorage.setItem(key, value);
    },
    [ANSWER_NAME, answerJson(granted)] as const,
  );
}
