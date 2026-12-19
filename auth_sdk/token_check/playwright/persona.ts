/**
 * Test personas for Playwright (auth_sdk decision 0007 item 8): an
 * `as_persona("<key>")` fixture that signs a synthetic account in to the
 * app under `wrangler dev`, makes it a tester, turns the persona on (which
 * loads its sample set) and checks `GET /v1/flags` says so. The steps are
 * the Rust `test-tenant persona` command's, so Playwright and the Worker
 * tests run one implementation.
 *
 * Only loopback `http://` URLs are ever called (PERF-201): the command
 * refuses anything else.
 *
 * In the app's `playwright.config.ts`, serve the stand-in tenant beside the
 * Worker and point the Worker at it:
 *
 * ```ts
 * const tenant = { dir: '.test-tenant', port: 8799 };
 * webServer: [
 *   { command: `${testTenant} serve --dir ${tenant.dir} --port ${tenant.port}`,
 *     url: `http://127.0.0.1:${tenant.port}/.well-known/jwks.json` },
 *   { command: `wrangler dev --var AUTH0_ISSUER:http://127.0.0.1:${tenant.port}/ ...`,
 *     url: 'http://127.0.0.1:8787/api/health' },
 * ]
 * ```
 *
 * where `testTenant` is {@link testTenantCommand}. Then in a spec, tag each
 * test with the persona it runs as (rule PER-006 looks for the tag):
 *
 * ```ts
 * import { test as base, expect } from '@playwright/test';
 * import { withPersonas } from '<repo>/auth_sdk/token_check/playwright/persona';
 * const test = withPersonas(base, { dir: '.test-tenant', app: 'http://127.0.0.1:8787',
 *   audience: 'https://manage.example/api', admin: 'owner' });
 *
 * test('a new fan is asked to pick a team @persona:new_fan', async ({ page, as_persona }) => {
 *   await as_persona('new_fan');
 *   await page.goto('/');
 * });
 * ```
 *
 * This file imports nothing from `@playwright/test`, so it works from the
 * app's own `node_modules` wherever the app lives.
 */

import { execFileSync } from 'node:child_process';
import * as path from 'node:path';

/** Where the app under test is, and who its synthetic admin is. */
export interface PersonaOptions {
  /** The folder `test-tenant serve --dir` uses. */
  dir: string;
  /** The Worker with the management routes, such as `http://127.0.0.1:8787`. */
  app: string;
  /** Where `GET /v1/flags` is, when another Worker serves it. */
  api?: string;
  /** The API identifier, the Worker's `AUTH0_AUDIENCE` under test. */
  audience: string;
  /** The synthetic account the Worker's `AUTHZ_RELATIONSHIPS` names as admin. */
  admin: string;
}

/** What `as_persona` answers: the persona that is now on. */
export interface PersonaSession {
  persona: string;
  sub: string;
  token: string;
  headers: Record<string, string>;
  flags: { flags: Record<string, string>; persona: { key: string; sample: string | null } | null };
}

function repoRoot(): string {
  return execFileSync('git', ['rev-parse', '--show-toplevel'], { encoding: 'utf8' }).trim();
}

/** The command that runs `test-tenant`, built once per clone by cargo. */
export function testTenantCommand(): string[] {
  const manifest = path.join(repoRoot(), 'auth_sdk', 'token_check', 'Cargo.toml');
  return [
    'cargo', 'run', '--quiet', '--manifest-path', manifest,
    '--features', 'test-identities', '--bin', 'test-tenant', '--',
  ];
}

/** Turns the persona `key` on for its synthetic account. */
export function startPersona(options: PersonaOptions, key: string): PersonaSession {
  const [cmd, ...args] = testTenantCommand();
  args.push(
    'persona', '--dir', options.dir, '--app', options.app,
    '--audience', options.audience, '--admin', options.admin, '--persona', key,
  );
  if (options.api) args.push('--api', options.api);
  const out = execFileSync(cmd, args, { encoding: 'utf8' });
  return JSON.parse(out.trim().split('\n').pop() ?? '') as PersonaSession;
}

// Structural types, so nothing here needs `@playwright/test` itself.
interface Route {
  request(): { url(): string; headers(): Record<string, string> };
  continue(options: { headers: Record<string, string> }): Promise<void>;
}
interface Page {
  route(match: (url: URL) => boolean, handler: (route: Route) => Promise<void>): Promise<void>;
}
type AsPersona = (key: string) => Promise<PersonaSession>;
interface Extendable<T> {
  extend<U>(fixtures: {
    as_persona: (args: { page: Page }, use: (fn: AsPersona) => Promise<void>) => Promise<void>;
  }): T & U;
}

/**
 * Adds the `as_persona` fixture to `base`. After it is called, every
 * request the page makes to the app or its API carries the persona's
 * token and `x-jimhillr-synthetic: 1`; requests to any other origin carry
 * neither.
 */
export function withPersonas<T extends Extendable<T>>(base: T, options: PersonaOptions) {
  const origins = new Set([new URL(options.app).origin, new URL(options.api ?? options.app).origin]);
  return base.extend<{ as_persona: AsPersona }>({
    as_persona: async ({ page }, use) => {
      await use(async (key: string) => {
        const session = startPersona(options, key);
        await page.route(
          (url) => origins.has(url.origin),
          (route) => route.continue({ headers: { ...route.request().headers(), ...session.headers } }),
        );
        return session;
      });
    },
  });
}
