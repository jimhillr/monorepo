import { execFileSync, spawn, spawnSync, type ChildProcess } from 'node:child_process';
import { closeSync, cpSync, existsSync, mkdirSync, mkdtempSync, openSync, readFileSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { createServer, type AddressInfo, type Server } from 'node:net';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

/**
 * Blue Eel's API Worker (../blue_eel_manage_worker) under `wrangler dev`,
 * for the end-to-end guardian and expert tests. Set up the way its own
 * tests/e2e.rs does: built with worker-build, a stand-in assets folder, the
 * admin's relationship, and a local D1 with `migrations/` applied and one
 * appointed domain expert. The build and that first D1 are made once a run
 * ({@link prepare}) and every Worker starts from them. Learner sharing
 * (sparkhill decision 0006 item 5) is turned on, for this run only, for
 * Blue Eel's dev origin.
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

/** Two free ports, held together until both are known, so they differ. */
async function freePorts(): Promise<[number, number]> {
  const hold = () =>
    new Promise<Server>((done, fail) => {
      const server = createServer();
      server.once('error', fail);
      server.listen(0, '127.0.0.1', () => done(server));
    });
  const servers = [await hold(), await hold()];
  const [port, inspector] = servers.map((server) => (server.address() as AddressInfo).port);
  await Promise.all(servers.map((server) => new Promise((done) => server.close(done))));
  return [port, inspector];
}

function run(command: string, args: string[]): void {
  const done = spawnSync(command, args, { cwd: WORKER_DIR, stdio: ['ignore', 'pipe', 'pipe'], encoding: 'utf8' });
  if (done.status !== 0) {
    throw new Error(`${command} ${args.join(' ')} failed:\n${done.stdout}\n${done.stderr}`);
  }
}

/** `wrangler.toml` without `[build]`, beside it so its relative paths hold; git ignores it. */
const CONFIG = '.wrangler.e2e.toml';

/** Where this run keeps what its Workers share: global-setup.ts makes it, and removes it at the end. */
let shared = process.env.BLUE_EEL_E2E_SHARED;

/**
 * Builds the Worker and its first D1, once a run: about a dozen spec files
 * each start a Worker, in parallel workers, and a build takes half a minute
 * even when nothing changed (wasm-opt runs again). The first to ask makes
 * them while the others wait. Returns the D1 folder to copy.
 *
 * `wrangler dev` runs `[build]` itself, so the Workers are served from
 * {@link CONFIG}, which has none: no second build, and none rewriting
 * `build/` under a Worker that is already serving it.
 */
async function prepare(): Promise<string> {
  shared ??= mkdtempSync(join(tmpdir(), 'blue-eel-e2e-shared-'));
  const state = join(shared, 'state');
  const lock = join(shared, 'lock');
  const deadline = Date.now() + 15 * 60 * 1000;
  for (;;) {
    // Renamed into place when whole, so it exists only once all is ready.
    if (existsSync(state)) return state;
    try {
      closeSync(openSync(lock, 'wx'));
      break;
    } catch {
      if (Date.now() > deadline) throw new Error(`${lock} was held for 15 minutes`);
      await new Promise((r) => setTimeout(r, 500));
    }
  }
  try {
    if (existsSync(state)) return state;
    run('worker-build', ['--release']);
    const config = readFileSync(join(WORKER_DIR, 'wrangler.toml'), 'utf8');
    const served = config.replace(/^\[build\]\n(?:(?!\[).*\n)*/m, '');
    if (served === config) throw new Error('wrangler.toml has no [build] to leave out');
    writeFileSync(join(WORKER_DIR, CONFIG), served);
    const making = join(shared, 'making');
    rmSync(making, { recursive: true, force: true });
    run('wrangler', ['d1', 'migrations', 'apply', 'DB', '--config', CONFIG, '--local', '--persist-to', making]);
    run('wrangler', ['d1', 'execute', 'DB', '--config', CONFIG, '--local', '--persist-to', making, '--command', EXPERT]);
    renameSync(making, state);
    return state;
  } finally {
    rmSync(lock, { force: true });
  }
}

/** The most times a Worker is started, each on new ports, when its port was taken. */
const STARTS = 3;

/** What `wrangler dev` prints when another program holds one of its ports. */
const PORT_TAKEN = /Address already in use|EADDRINUSE/i;

/** What `wrangler dev` prints once it serves, up to the address, which it may color. */
const READY = 'Ready on';

/** A running Worker: its origin, its local D1 and how to stop it. */
export class ManageWorker {
  private constructor(
    readonly origin: string,
    private readonly dir: string,
    private readonly child: ChildProcess,
  ) {}

  /**
   * Starts the Worker for `learnerOrigin`, with `vars` set on top of
   * `wrangler.toml`'s (learner sharing on, unless they say otherwise).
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

    cpSync(await prepare(), state, { recursive: true });

    const args = [
      '--persist-to', state,
      '--assets', assets,
      '--env-file', envFile,
      ...Object.entries({ LEARNER_SHARING: 'on', ...vars, LEARNER_ORIGINS: learnerOrigin }).flatMap(([name, value]) => ['--var', `${name}:${value}`]),
    ];
    for (let attempt = 1; ; attempt++) {
      const worker = await ManageWorker.serve(dir, args);
      if (await worker.answers()) return worker;
      const text = worker.log();
      // Something else took a port after freePorts let go of it.
      if (attempt < STARTS && worker.child.exitCode !== null && PORT_TAKEN.test(text)) continue;
      await worker.stop();
      throw new Error(`wrangler dev stopped, or did not start within 2 minutes; its log:\n${text}`);
    }
  }

  /** Runs `wrangler dev` with `args` on two free ports, its log in `dir`. */
  private static async serve(dir: string, args: string[]): Promise<ManageWorker> {
    // Without a port of its own for the inspector, two Workers starting at
    // once both pick wrangler's default, and one of them stops.
    const [port, inspector] = await freePorts();
    const log = join(dir, 'wrangler.log');
    writeFileSync(log, '');
    const child = spawn(
      'sh',
      [
        '-c',
        'exec wrangler "$@" >>"$LOG" 2>&1',
        'wrangler',
        'dev', '--config', CONFIG, '--ip', '127.0.0.1', '--port', String(port), '--inspector-port', String(inspector),
        ...args,
      ],
      { cwd: WORKER_DIR, stdio: 'ignore', env: { ...process.env, LOG: log } },
    );
    return new ManageWorker(`http://127.0.0.1:${port}`, dir, child);
  }

  /** Whether the Worker answers within 2 minutes; false at once when it stops. */
  private async answers(): Promise<boolean> {
    const deadline = Date.now() + 120_000;
    while (Date.now() < deadline && this.child.exitCode === null) {
      try {
        // Its own log says so too: another test's Worker may answer on a port it took.
        if ((await fetch(`${this.origin}/api/health`)).status === 200 && this.log().includes(READY)) return true;
      } catch {
        // Not listening yet.
      }
      await new Promise((r) => setTimeout(r, 500));
    }
    return false;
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
      ['d1', 'execute', 'DB', '--config', CONFIG, '--local', '--persist-to', join(this.dir, 'state'), '--json', '--command', sql],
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
      ['d1', 'execute', 'DB', '--config', CONFIG, '--local', '--persist-to', join(this.dir, 'state'), '--file', file],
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
