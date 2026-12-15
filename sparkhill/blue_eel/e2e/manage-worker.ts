import { execFileSync, spawn, spawnSync, type ChildProcess } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

/**
 * Blue Eel's management app Worker (../blue_eel_manage_worker) under
 * `wrangler dev`, for the end-to-end sharing test. Set up the way its own
 * tests/e2e.rs does: built with worker-build, a stand-in assets folder, the
 * admin's relationship, and a local D1 with `migrations/` applied and one
 * appointed domain expert. Learner sharing (sparkhill decision 0005) is
 * turned on, for this run only, for Blue Eel's dev origin.
 */

/** The Worker's project folder, whose wrangler.toml and migrations are used. */
export const WORKER_DIR = resolve(__dirname, '../../blue_eel_manage_worker');

/** The admin, as `chores authz open` prints the sealed grant (as in tests/e2e.rs). */
const RELATIONSHIPS = 'blue_eel:main#admin@user:auth0|owner';

/** The one domain expert the admin appointed, as the Experts page stores them. */
export const EXPERT_EMAIL = 'ana@example.com';
const EXPERT = `INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at) VALUES ('auth0|expert', 'domain_expert', '${EXPERT_EMAIL}', 'auth0|owner', 1797033600)`;

/** The tools the Worker needs; `ci` in blue_eel's mise.toml installs them. */
export function missingTools(): string[] {
  return ['wrangler', 'worker-build'].filter(
    (tool) => spawnSync('sh', ['-c', `command -v ${tool}`]).status !== 0,
  );
}

async function freePort(): Promise<number> {
  return new Promise((done, fail) => {
    const server = createServer();
    server.once('error', fail);
    server.listen(0, '127.0.0.1', () => {
      const address = server.address();
      server.close(() => (typeof address === 'object' && address ? done(address.port) : fail(new Error('no port'))));
    });
  });
}

function run(command: string, args: string[]): void {
  const done = spawnSync(command, args, { cwd: WORKER_DIR, stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' });
  if (done.status !== 0) {
    throw new Error(`${command} ${args.join(' ')} failed:\n${done.stdout}\n${done.stderr}`);
  }
}

/** A running Worker: its origin, its local D1 and how to stop it. */
export class ManageWorker {
  private constructor(
    readonly origin: string,
    private readonly dir: string,
    private readonly child: ChildProcess,
  ) {}

  /** Builds and starts the Worker with sharing on for `learnerOrigin`. */
  static async start(learnerOrigin: string): Promise<ManageWorker> {
    const dir = mkdtempSync(join(tmpdir(), 'blue-eel-sharing-e2e-'));
    const assets = join(dir, 'assets');
    mkdirSync(assets);
    writeFileSync(join(assets, 'index.html'), '<!doctype html><title>manage e2e</title>');
    // An env file because the relationship holds colons.
    const envFile = join(dir, 'authz.env');
    writeFileSync(envFile, `AUTHZ_RELATIONSHIPS="${RELATIONSHIPS}"\n`);
    const state = join(dir, 'state');

    run('worker-build', ['--release']);
    run('wrangler', ['d1', 'migrations', 'apply', 'DB', '--local', '--persist-to', state]);
    run('wrangler', ['d1', 'execute', 'DB', '--local', '--persist-to', state, '--command', EXPERT]);

    const port = await freePort();
    const log = join(dir, 'wrangler.log');
    writeFileSync(log, '');
    const child = spawn(
      'sh',
      [
        '-c',
        'exec wrangler "$@" >>"$LOG" 2>&1',
        'wrangler',
        'dev', '--ip', '127.0.0.1', '--port', String(port),
        '--persist-to', state,
        '--assets', assets,
        '--env-file', envFile,
        '--var', 'LEARNER_SHARING:on',
        '--var', `LEARNER_ORIGINS:${learnerOrigin}`,
      ],
      { cwd: WORKER_DIR, stdio: 'ignore', env: { ...process.env, LOG: log } },
    );
    const worker = new ManageWorker(`http://127.0.0.1:${port}`, dir, child);
    const deadline = Date.now() + 120_000;
    while (Date.now() < deadline) {
      try {
        if ((await fetch(`${worker.origin}/api/health`)).status === 200) return worker;
      } catch {
        // Not listening yet.
      }
      await new Promise((r) => setTimeout(r, 500));
    }
    const text = worker.log();
    await worker.stop();
    throw new Error(`wrangler dev did not start within 2 minutes; its log:\n${text}`);
  }

  /** What `wrangler dev` printed. */
  log(): string {
    try {
      return readFileSync(join(this.dir, 'wrangler.log'), 'utf8');
    } catch {
      return '';
    }
  }

  /** The rows `sql` reads from the Worker's local D1. */
  query(sql: string): Record<string, unknown>[] {
    const out = execFileSync(
      'wrangler',
      ['d1', 'execute', 'DB', '--local', '--persist-to', join(this.dir, 'state'), '--json', '--command', sql],
      { cwd: WORKER_DIR, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] },
    );
    return JSON.parse(out)[0].results;
  }

  /** Stops `wrangler dev` (SIGTERM first, so it stops its workerd) and removes the folder. */
  async stop(): Promise<void> {
    if (this.child.exitCode === null) {
      const exited = new Promise((r) => this.child.once('exit', r));
      this.child.kill('SIGTERM');
      await Promise.race([exited, new Promise((r) => setTimeout(r, 10_000))]);
      if (this.child.exitCode === null) this.child.kill('SIGKILL');
    }
    rmSync(this.dir, { recursive: true, force: true });
  }
}
