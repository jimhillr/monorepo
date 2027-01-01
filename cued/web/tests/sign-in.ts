import { execFileSync } from 'child_process';
import { createHash, createSign, generateKeyPairSync } from 'crypto';
import { join } from 'path';
import { expect, type Page, type Route } from '@playwright/test';

/**
 * Plays the sign-in page's server inside the browser's network layer. The
 * app checks the ID token it gives for real, and the access token is one the
 * Worker checks for real: `test-tenant` signs it for the stand-in tenant
 * that ../../worker/examples/local.rs runs.
 */

const TENANT = 'https://account.jimhillr.com';
const AUDIENCE = 'https://cued.jimhillr.com/api';
const { publicKey, privateKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
const base64url = (value: string | Buffer) => Buffer.from(value).toString('base64url');

function idToken(claims: object): string {
  const input = [{ alg: 'RS256', typ: 'JWT', kid: 'k1' }, claims]
    .map((part) => base64url(JSON.stringify(part)))
    .join('.');
  return `${input}.${createSign('RSA-SHA256').update(input).sign(privateKey).toString('base64url')}`;
}

/** The Worker's token for the made-up account `name`. */
function accessToken(name: string): string {
  const root = join(__dirname, '../../..');
  const args = [
    ['run', '--quiet', '--manifest-path', join(root, 'auth_sdk/token_check/Cargo.toml')],
    ['--features', 'test-identities', '--bin', 'test-tenant', '--', 'token'],
    ['--dir', join(root, 'cued/worker/target/local/tenant')],
    ['--name', name, '--audience', AUDIENCE],
  ].flat();
  return execFileSync('cargo', args, { encoding: 'utf8' }).trim();
}

/** Lets `name` through whenever the page asks someone to sign in. */
export async function playTenant(page: Page, name: string): Promise<void> {
  const token = accessToken(name);
  await playAccountService(page);
  const json = (route: Route, body: object) =>
    route.fulfill({
      json: body,
      headers: { 'access-control-allow-origin': new URL(page.url()).origin },
    });
  let asked = new URLSearchParams();
  await page.route(`${TENANT}/**`, async (route) => {
    const url = new URL(route.request().url());
    switch (url.pathname) {
      case '/.well-known/openid-configuration':
        return json(route, {
          issuer: `${TENANT}/`,
          authorization_endpoint: `${TENANT}/authorize`,
          token_endpoint: `${TENANT}/oauth/token`,
          jwks_uri: `${TENANT}/.well-known/jwks.json`,
          response_types_supported: ['code'],
          subject_types_supported: ['public'],
          id_token_signing_alg_values_supported: ['RS256'],
        });
      case '/.well-known/jwks.json': {
        const key = { ...publicKey.export({ format: 'jwk' }), kid: 'k1', use: 'sig', alg: 'RS256' };
        return json(route, { keys: [key] });
      }
      case '/authorize': {
        asked = url.searchParams;
        expect(asked.get('audience')).toBe(AUDIENCE);
        const back = new URL(asked.get('redirect_uri') ?? '');
        back.searchParams.set('code', 'made-up-code');
        back.searchParams.set('state', asked.get('state') ?? '');
        return route.fulfill({
          contentType: 'text/html',
          body: `<!doctype html><title>Signing in</title><script>location.replace(${JSON.stringify(back)})</script>`,
        });
      }
      case '/oauth/token': {
        const form = new URLSearchParams(route.request().postData() ?? '');
        const verifier = form.get('code_verifier') ?? '';
        const challenge = createHash('sha256').update(verifier).digest('base64url');
        if (challenge !== asked.get('code_challenge')) return route.abort();
        const now = Math.floor(Date.now() / 1000);
        return json(route, {
          access_token: token,
          id_token: idToken({
            iss: `${TENANT}/`,
            aud: asked.get('client_id'),
            sub: `auth0|${name}`,
            name,
            nonce: asked.get('nonce'),
            iat: now,
            exp: now + 3600,
          }),
          token_type: 'Bearer',
          expires_in: 3600,
        });
      }
      default:
        return route.abort();
    }
  });
}

/**
 * Plays the account service, which the Worker reaches over a binding that
 * isn't there on this machine.
 */
async function playAccountService(page: Page): Promise<void> {
  let state: object = { state: 'open' };
  await page.route('**/api/account/deletion', (route) => {
    const body = route.request().postData();
    const action = body ? JSON.parse(body).action : null;
    if (action === 'delete') state = { state: 'deleted', erase_at: Date.now() + 90 * 86_400_000 };
    if (action === 'keep') state = { state: 'open' };
    return route.fulfill({ json: state });
  });
}

/** Agrees to what the first page asks. */
export async function agree(page: Page): Promise<void> {
  await page.getByRole('button', { name: 'I agree' }).click();
  await expect(page.getByRole('heading', { name: 'Before you start' })).toBeHidden();
}

/** Opens `path` as `name`, by pressing Sign in there, for the first time. */
export async function signIn(page: Page, name: string, path = '/'): Promise<void> {
  await playTenant(page, name);
  await page.goto(path);
  await page.getByRole('main').getByRole('button', { name: 'Sign in with jimhillr' }).click();
  await expect(page.getByRole('navigation', { name: 'Pages' })).toBeVisible();
  await agree(page);
}
