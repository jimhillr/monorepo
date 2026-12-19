import { execFileSync, spawn, type ChildProcess } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import { testTenantCommand } from '../../../auth_sdk/token_check/playwright/persona';

/**
 * The stand-in Auth0 tenant (auth_sdk decision 0007 item 8, `test-tenant`
 * in ../../../auth_sdk/token_check): it serves a JWKS on loopback and signs
 * real RS256 tokens for synthetic accounts at `test.invalid`, each with a
 * verified email, so the API Worker under `wrangler dev` checks them
 * exactly as it checks Auth0's.
 */
export class TestTenant {
  private constructor(
    readonly issuer: string,
    private readonly dir: string,
    private readonly child: ChildProcess,
  ) {}

  /** Builds `test-tenant` (once per clone) and serves a new tenant. */
  static async start(): Promise<TestTenant> {
    const dir = mkdtempSync(join(tmpdir(), 'blue-eel-test-tenant-'));
    const [cmd, ...args] = testTenantCommand();
    const child = spawn(cmd, [...args, 'serve', '--dir', dir], { stdio: ['ignore', 'pipe', 'pipe'] });
    let errors = '';
    child.stderr?.on('data', (chunk) => (errors += chunk));
    const first = await new Promise<string | undefined>((done) => {
      const lines = createInterface({ input: child.stdout! });
      lines.once('line', (line) => done(line));
      child.once('exit', () => done(undefined));
    });
    if (!first) {
      rmSync(dir, { recursive: true, force: true });
      throw new Error(`test-tenant serve stopped:\n${errors}`);
    }
    return new TestTenant(JSON.parse(first).issuer, dir, child);
  }

  /** A signed token for the synthetic account `name`, for the API `audience`. */
  token(name: string, audience: string): string {
    const [cmd, ...args] = testTenantCommand();
    return execFileSync(cmd, [...args, 'token', '--dir', this.dir, '--name', name, '--audience', audience], {
      encoding: 'utf8',
    }).trim();
  }

  /** Stops serving and removes the tenant's folder. */
  stop(): void {
    this.child.kill('SIGTERM');
    rmSync(this.dir, { recursive: true, force: true });
  }
}
