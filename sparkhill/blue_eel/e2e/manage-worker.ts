import { execFileSync, spawn, spawnSync, type ChildProcess } from 'node:child_process';
import { closeSync, mkdirSync, mkdtempSync, openSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

/**
 * Blue Eel's API Worker (../blue_eel_manage_worker) under `wrangler dev`,
 * for the end-to-end guardian and expert tests. Set up the way its own
 * tests/e2e.rs does: built with worker-build, a stand-in assets folder, the
 * admin's relationship, and a local D1 with `migrations/` applied and one
 * appointed domain expert. Learner sharing (sparkhill decision 0006 item
 * 5) is turned on, for this run only, for Blue Eel's dev origin.
 */

/** The Worker's project folder, whose wrangler.toml and migrations are used. */
export const WORKER_DIR = resolve(__dirname, '../../blue_eel_manage_worker');

/** The admin, as `chores authz open` prints the sealed grant (as in tests/e2e.rs). */
const ADMIN = 'auth0|owner';

/** The admin's relationship for `admin`'s Auth0 user ID. */
function relationships(admin: string): string {
  return `blue_eel:main#admin@user:${admin}`;
}

/** The one domain expert the admin appointed, as the Experts page stores them. */
export const EXPERT_EMAIL = 'ana@example.com';
const EXPERT = `INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at) VALUES ('auth0|expert', 'domain_expert', '${EXPERT_EMAIL}', 'auth0|owner', 1797033600)`;

/** The live version of an agreement in sparkhill/docs/privacy/, which someone past it agreed to. */
function live(name: string): number {
  const file = readFileSync(resolve(WORKER_DIR, `../docs/privacy/${name}.toml`), 'utf8');
  return Number(/^version = (\d+)$/m.exec(file)![1]);
}

export const EXPERT_AGREEMENT = live('expert-agreement');
export const LEARNER_NOTICE = live('learner-notice');
export const SCHOOL_NOTICE = live('school-notice');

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

/**
 * Runs `worker-build` with the Worker's folder to itself: the sharing and
 * guardian tests run in parallel workers, and two builds writing the same
 * `build/` folder at once could leave it half written.
 */
async function build(): Promise<void> {
  const lock = join(tmpdir(), 'blue-eel-api-worker-build.lock');
  const deadline = Date.now() + 15 * 60 * 1000;
  for (;;) {
    try {
      closeSync(openSync(lock, 'wx'));
      break;
    } catch {
      if (Date.now() > deadline) throw new Error(`${lock} was held for 15 minutes`);
      await new Promise((r) => setTimeout(r, 1000));
    }
  }
  try {
    run('worker-build', ['--release']);
  } finally {
    rmSync(lock, { force: true });
  }
}

/** A running Worker: its origin, its local D1 and how to stop it. */
export class ManageWorker {
  private constructor(
    readonly origin: string,
    private readonly dir: string,
    private readonly child: ChildProcess,
  ) {}

  /**
   * Builds and starts the Worker for `learnerOrigin`, with `vars` set on
   * top of `wrangler.toml`'s (learner sharing on, unless they say otherwise).
   * `admin` is the admin's user ID, such as a stand-in tenant's `test|jim`.
   */
  static async start(
    learnerOrigin: string,
    vars: Record<string, string> = {},
    admin: string = ADMIN,
  ): Promise<ManageWorker> {
    const dir = mkdtempSync(join(tmpdir(), 'blue-eel-sharing-e2e-'));
    const assets = join(dir, 'assets');
    mkdirSync(assets);
    writeFileSync(join(assets, 'index.html'), '<!doctype html><title>manage e2e</title>');
    // An env file because the relationship holds colons.
    const envFile = join(dir, 'authz.env');
    writeFileSync(envFile, `AUTHZ_RELATIONSHIPS="${relationships(admin)}"\n`);
    const state = join(dir, 'state');

    await build();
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
        ...Object.entries({ LEARNER_SHARING: 'on', ...vars, LEARNER_ORIGINS: learnerOrigin }).flatMap(([name, value]) => ['--var', `${name}:${value}`]),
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

  /** Runs the SQL statements `sql` on the Worker's local D1, to set up a test. */
  execute(sql: string): void {
    const file = join(this.dir, 'setup.sql');
    writeFileSync(file, sql);
    execFileSync(
      'wrangler',
      ['d1', 'execute', 'DB', '--local', '--persist-to', join(this.dir, 'state'), '--file', file],
      { cwd: WORKER_DIR, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] },
    );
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
