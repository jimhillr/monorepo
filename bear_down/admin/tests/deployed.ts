import { expect, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/** The page, its headers in production and the live service, all pretend. */

const RULES = readFileSync(join(__dirname, '../../web/public/_headers'), 'utf8').split('\n');

/** What Cloudflare Pages sends with /admin: its own rule in _headers. */
function adminHeaders(): Record<string, string> {
  const headers: Record<string, string> = {};
  for (const line of RULES.slice(RULES.indexOf('/admin') + 1)) {
    if (line.trim().startsWith('!')) continue;
    const header = /^\s+([\w-]+):\s*(.+)$/.exec(line);
    if (!header) break;
    headers[header[1].toLowerCase()] = header[2].trim();
  }
  return headers;
}

/** Adds the production headers to /admin and keeps what they blocked. */
export async function asDeployed(page: Page): Promise<string[]> {
  const headers = adminHeaders();
  expect(headers['content-security-policy']).toContain('account.jimhillr.com');
  await page.route(
    (url) => url.pathname === '/admin',
    async (route) => {
      const response = await route.fetch();
      const body = await response.text();
      await route.fulfill({ response, body, headers: { ...response.headers(), ...headers } });
    },
  );
  const blocked: string[] = [];
  page.on('console', (msg) => {
    const text = msg.text();
    // dx serve's reload socket, which production has none of.
    if (text.includes('Content Security Policy') && !text.includes('/_dioxus')) blocked.push(text);
  });
  return blocked;
}

const LEVELS = [
  { relation: 'admin', name: 'Admin', description: 'Everything, and gives access to others.' },
  { relation: 'tester', name: 'Tester', description: 'Tries what is not finished yet.' },
];

/** A month of made-up counts, the last day yesterday and one day with none. */
function traffic() {
  const date = (ago: number) => new Date(Date.now() - ago * 86_400_000).toISOString().slice(0, 10);
  const days = Array.from({ length: 30 }, (_, at) => at + 1)
    .filter((ago) => ago !== 12)
    .map((ago) => ({ date: date(ago), visitors: 40 + ((ago * 37) % 61), visits: 90 + ((ago * 53) % 97) }));
  const visitors = days.map((day) => day.visitors);
  return {
    today: { date: date(0), visitors: 31, visits: 58 },
    last_30_days: {
      visits: days.reduce((sum, day) => sum + day.visits, 0),
      visitors_at_least: Math.max(...visitors),
      visitors_at_most: visitors.reduce((sum, count) => sum + count, 0),
    },
    days,
  };
}

/** The live service, for an account that is an admin or a stranger. */
export async function pretendWorker(page: Page, { admin = false, owner = false, problems = [] as object[] }) {
  const seen = { tokens: new Set<string | null>(), becameAdmin: false };
  await page.route('**/api/**', async (route) => {
    const request = route.request();
    const path = new URL(request.url()).pathname;
    seen.tokens.add(await request.headerValue('authorization'));
    const answer = (json: object, status = 200) => route.fulfill({ json, status });
    switch (path) {
      case '/api/problems':
        return answer({ problems });
      case '/api/me':
        return answer({
          email: 'sam@example.com',
          appoint: admin,
          tester: admin,
          waiting: admin ? 1 : 0,
          admin_changes: [],
        });
      case '/api/access':
        return answer({
          levels: LEVELS,
          requests: [{ sub: 'auth0|ana', name: 'Ana', email: 'ana@example.com', requested_at: 1766700000 }],
          people: [{ sub: 'auth0|sam', label: 'Sam', relation: 'admin', appointed_at: 1766600000 }],
          history: [{ id: 1, at: 1766600000, text: 'Sam became the first admin.' }],
          admins_in_app: true,
          labels: true,
        });
      case '/api/traffic':
        return answer(traffic());
      case '/api/flags':
        return answer({
          flags: [
            {
              key: 'runway_bar',
              description: 'Runway bar: the thin strip that shows how Bear Down is doing.',
              choices: ['off', 'on'],
              default: 'off',
              on: 'on',
              people_only: 'sponsorship is live',
              state: 'some',
              people: [],
            },
          ],
          people: [{ sub: 'auth0|sam', who: 'Sam' }],
          history: [],
        });
      case '/api/access/owner':
        if (request.method() === 'POST') seen.becameAdmin = true;
        return answer({ may_become_admin: owner });
      default:
        return route.abort();
    }
  });
  return seen;
}
