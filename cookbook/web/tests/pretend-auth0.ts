import { createHash, createSign, generateKeyPairSync, type KeyObject } from 'crypto';
import type { Page, Route } from '@playwright/test';

/**
 * A pretend Auth0 tenant inside the browser's network layer: it answers
 * discovery, the keys, the authorize redirect and the code exchange for one
 * made-up account, so a test can sign in with no network and no real
 * account. The app checks its ID token for real (signature, nonce, PKCE).
 */

const TENANT = 'https://account.jimhillr.com';
const CORS = { 'access-control-allow-origin': '*' };

const { publicKey, privateKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
const { privateKey: strangersKey } = generateKeyPairSync('rsa', { modulusLength: 2048 });
const base64url = (value: string | Buffer) => Buffer.from(value).toString('base64url');

function jwt(claims: object, key: KeyObject): string {
  const input = [{ alg: 'RS256', typ: 'JWT', kid: 'k1' }, claims]
    .map((part) => base64url(JSON.stringify(part)))
    .join('.');
  return `${input}.${createSign('RSA-SHA256').update(input).sign(key).toString('base64url')}`;
}

export interface PretendAuth0 {
  /** The access token the app was given, once it has signed in. */
  accessToken: string;
  /** The API each sign-in asked for, in order (`null` for none). */
  audiences: (string | null)[];
  /** Whether the shared sign-in page remembers the account, from any app. */
  signedIn: boolean;
  /** How many times an app asked that page, in a hidden frame, who it is. */
  silentAsks: number;
  /** Claims to put in the ID token instead of the good ones. */
  claims: object;
  /** Signs the ID token with a key the tenant does not publish. */
  forged: boolean;
}

/** Signs `sub`, called `name`, in whenever the page asks the tenant to. */
export async function pretendAuth0(page: Page, sub: string, name: string): Promise<PretendAuth0> {
  const tenant: PretendAuth0 = {
    accessToken: 'made-up-access-token',
    audiences: [],
    signedIn: false,
    silentAsks: 0,
    claims: {},
    forged: false,
  };
  let asked = new URLSearchParams();
  const json = (route: Route, body: object) => route.fulfill({ json: body, headers: CORS });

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
        tenant.audiences.push(asked.get('audience'));
        if (asked.get('prompt') === 'none') {
          // As Auth0 answers a hidden frame: a message to the page around it,
          // and only if that page is the app's.
          tenant.silentAsks += 1;
          const state = asked.get('state');
          const response = tenant.signedIn
            ? { code: 'made-up-code', state }
            : { error: 'login_required', error_description: 'Login required', state };
          const message = JSON.stringify({ type: 'authorization_response', response });
          const app = JSON.stringify(new URL(asked.get('redirect_uri') ?? '').origin);
          return route.fulfill({
            contentType: 'text/html',
            body: `<!doctype html><script>parent.postMessage(${message}, ${app})</script>`,
          });
        }
        tenant.signedIn = true;
        const back = new URL(asked.get('redirect_uri') ?? '');
        back.searchParams.set('code', 'made-up-code');
        back.searchParams.set('state', asked.get('state') ?? '');
        // A page that moves on, not a 302: WebKit can't be given a pretend
        // redirect ("Cannot fulfill with redirect status").
        return route.fulfill({
          contentType: 'text/html',
          body: `<!doctype html><title>Signing in</title><script>location.replace(${JSON.stringify(back)})</script>`,
        });
      }
      case '/oauth/token': {
        const form = new URLSearchParams(route.request().postData() ?? '');
        const challenge = createHash('sha256')
          .update(form.get('code_verifier') ?? '')
          .digest('base64url');
        if (challenge !== asked.get('code_challenge')) return route.abort();
        const now = Math.floor(Date.now() / 1000);
        const claims = {
          iss: `${TENANT}/`,
          aud: asked.get('client_id'),
          sub,
          name,
          nonce: asked.get('nonce'),
          iat: now,
          exp: now + 3600,
          ...tenant.claims,
        };
        return json(route, {
          access_token: tenant.accessToken,
          id_token: jwt(claims, tenant.forged ? strangersKey : privateKey),
          token_type: 'Bearer',
          expires_in: 3600,
        });
      }
      case '/oidc/logout':
        tenant.signedIn = false;
        return route.fulfill({ contentType: 'text/html', body: 'Signed out' });
      default:
        return route.abort();
    }
  });
  return tenant;
}
