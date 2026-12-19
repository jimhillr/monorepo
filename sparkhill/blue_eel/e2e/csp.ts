import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test as base } from '@playwright/test';

/**
 * Every Blue Eel test runs under the Content Security Policy the live site
 * sends (`../blue_eel_cloudflare/_headers`), and fails if the page breaks
 * it (SPK-T15 in ../docs/threat.toml). `dx serve` sends no policy, so each
 * page this run serves gets the header added here; a live run (BASE_URL)
 * already gets it from Cloudflare Pages.
 *
 * Specs import `test` and `expect` from here instead of
 * `@playwright/test`; everything else is passed through.
 */

export * from '@playwright/test';

/** The policy in `_headers`' `/*` rule. */
export function sitePolicy(): string {
  const headers = readFileSync(resolve(__dirname, '../../blue_eel_cloudflare/_headers'), 'utf8');
  const line = headers
    .split('\n')
    .map((l) => l.trim())
    .find((l) => l.startsWith('Content-Security-Policy:'));
  if (!line) throw new Error('_headers has no Content-Security-Policy');
  return line.slice('Content-Security-Policy:'.length).trim();
}

/**
 * What only `dx serve` loads: its dev-build toast's Inter font from Google
 * Fonts (as privacy.spec.ts notes). The release build has no toast.
 */
const DEV_SERVER_ONLY = ['https://fonts.googleapis.com', 'https://fonts.gstatic.com'];

/** One report of the page breaking the policy. */
export type Violation = { directive: string; blocked: string; source: string; sample: string; page: string };

export const test = base.extend<{ csp: Violation[] }>({
  csp: [
    async ({ context, baseURL }, use, testInfo) => {
      const violations: Violation[] = [];
      const live = !!process.env.BASE_URL;
      const origin = new URL(baseURL ?? 'http://localhost:8080').origin;
      if (!live) {
        const policy = sitePolicy();
        await context.route(
          (url) => url.origin === origin,
          async (route) => {
            const request = route.request();
            if (!request.isNavigationRequest()) return route.fallback();
            const response = await route.fetch();
            await route.fulfill({
              response,
              headers: { ...response.headers(), 'content-security-policy': policy },
            });
          },
        );
      }
      await context.exposeBinding('__blueEelCsp', ({ page }, v: Omit<Violation, 'page'>) => {
        if (!live && DEV_SERVER_ONLY.some((host) => v.blocked.startsWith(host))) return;
        violations.push({ ...v, page: page.url() });
      });
      await context.addInitScript(() => {
        document.addEventListener('securitypolicyviolation', (e) => {
          (window as any).__blueEelCsp?.({
            directive: e.effectiveDirective,
            blocked: e.blockedURI,
            source: `${e.sourceFile}:${e.lineNumber}`,
            sample: e.sample,
          });
        });
      });
      await use(violations);
      if (violations.length > 0) {
        await testInfo.attach('csp-violations', { body: JSON.stringify(violations, null, 2), contentType: 'application/json' });
      }
      base.expect(violations, 'the page broke the Content Security Policy in _headers').toEqual([]);
    },
    { auto: true },
  ],
});
