import { expect, test, type Page, type TestInfo } from './csp';

/**
 * Step 4 of ../../issues/bevy-practice-screen-experiment.md: how the Bevy
 * practice screen (the practice-screen mode's `bevy` choice, src/bevy_js.rs)
 * compares with the canvas on a throttled phone. Nothing here is a budget
 * yet; each test records what it measured as an annotation, and the numbers
 * go in ../../blue_eel_bevy/README.md ("Measures") for the decision record
 * (step 5). Only a site that serves the Bevy build is measured: the live
 * site, or `mise run bevy` then `mise run dev`. Run them with:
 *   BASE_URL=https://blue-eel.jimhillr.com npx playwright test e2e/bevy-speed.spec.ts --project chromium
 */

/** Bevy draws with WebGL2; headless Chromium has it only through SwiftShader. */
test.use({
  launchOptions: {
    executablePath: process.env.PLAYWRIGHT_CHROMIUM_PATH || undefined,
    args: ['--use-angle=swiftshader', '--enable-unsafe-swiftshader'],
  },
});

const SCREENS = ['canvas', 'bevy'] as const;
type Screen = (typeof SCREENS)[number];

/**
 * A fast device (no slowdown) and Lighthouse's mid-range phone (4x CPU,
 * SPRK-013). SwiftShader draws Bevy's WebGL2 on the CPU in the GPU
 * process, which the slowdown doesn't reach, so the GPU side is neither a
 * phone's nor slowed down.
 */
const CPU_RATES = [1, 4] as const;

/** The pen's pace: a move every 16 ms, a finger on a 60 Hz screen. */
const MOVE_EVERY_MS = 16;

/** Whether this site serves the Bevy build. */
async function bevyServed(page: Page): Promise<boolean> {
  const response = await page.request.get('/bevy/game.js');
  return response.ok() && (response.headers()['content-type'] ?? '').includes('javascript');
}

/** Lighthouse's mobile CPU (PERF-302, `rate` 4), and its network too with `network`. */
async function slowPhone(page: Page, network: boolean, rate = 4) {
  const cdp = await page.context().newCDPSession(page);
  if (network) {
    await cdp.send('Network.enable');
    await cdp.send('Network.emulateNetworkConditions', {
      offline: false,
      latency: 150,
      downloadThroughput: 1.6e6 / 8,
      uploadThroughput: 750e3 / 8,
    });
  }
  await cdp.send('Emulation.setCPUThrottlingRate', { rate });
  return cdp;
}

/** Records a measure on the test. */
function measured(info: TestInfo, description: string) {
  info.annotations.push({ type: 'measured', description });
}

/**
 * Counts frames from the page's side, and lets a test look at the
 * practice screen in the frame it was drawn. A WebGL canvas can be read
 * only before the frame is shown, so every requestAnimationFrame callback
 * (Bevy draws in its own) is followed by `__eelSample`; a 2D canvas can be
 * read at any time, so the page's own frame loop samples it.
 */
function frameProbe() {
  const raf = window.requestAnimationFrame.bind(window);
  const w = window as any;
  w.__eelPageFrames = [] as number[];
  w.__eelScreenFrames = [] as number[];
  w.__eelSample = null;
  window.requestAnimationFrame = (callback) =>
    raf((time) => {
      callback(time);
      w.__eelScreenFrames.push(performance.now());
      if (w.__eelSample) w.__eelSample(true);
    });
  const loop = () => {
    w.__eelPageFrames.push(performance.now());
    if (w.__eelSample) w.__eelSample(false);
    raf(loop);
  };
  raf(loop);
}

/** Turns the practice screen to `screen` with an expert's setup link and opens the letter b, ready to trace. */
async function practiceOn(page: Page, screen: Screen) {
  await page.goto(`/letter#setup=v1;practice-screen=${screen}`);
  await page.getByRole('dialog', { name: 'Set up Blue Eel for a learner' }).getByRole('button', { name: /^Save for / }).click();
  await page.getByRole('button', { name: 'Start' }).click();
  if (screen === 'bevy') {
    await expect.poll(() => page.evaluate(() => (window as any).eelBevy?.state()), { timeout: 60_000 }).toBe('ready');
    await expect(page.locator('canvas#eel-canvas')).toHaveAttribute('data-eel-bevy', '');
  }
  await page.getByRole('button', { name: "I'm Ready to Try" }).click();
}

type Point = { x: number; y: number; type?: string };

/** The demonstration's strokes, in canvas pixels. */
async function strokes(page: Page): Promise<Point[][]> {
  const path = await page.evaluate(() => (window as any).eelCanvas.demonstrationPath() as Point[]);
  const out: Point[][] = [];
  for (const p of path) {
    if (p.type === 'start' || out.length === 0) out.push([]);
    out[out.length - 1].push(p);
  }
  return out;
}

/** Draws `lines` with the mouse at the pen's pace, from the canvas's corner `box`. */
async function draw(page: Page, box: { x: number; y: number }, lines: Point[][]) {
  for (const line of lines) {
    await page.mouse.move(box.x + line[0].x, box.y + line[0].y);
    await page.mouse.down();
    for (const p of line.slice(1)) {
      await page.mouse.move(box.x + p.x, box.y + p.y);
      await page.waitForTimeout(MOVE_EVERY_MS);
    }
    await page.mouse.up();
  }
}

/** The value at fraction `q` of sorted `values`. */
function quantile(values: number[], q: number): number {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * q))];
}

test.describe('Bevy practice screen measures @perf @req:SPRK-013', () => {
  test.beforeEach(async ({ page }) => {
    test.skip(!(await bevyServed(page)), 'no Bevy build here; `mise run bevy` puts one in public/bevy');
  });

  test('what the Bevy screen downloads, and how long it takes to start on a slow phone', async ({ page }, info) => {
    test.setTimeout(180_000);
    const sizes: Promise<[string, number, number]>[] = [];
    page.on('response', (response) => {
      const url = new URL(response.url());
      if (!url.pathname.startsWith('/bevy/')) return;
      sizes.push(
        Promise.all([response.request().sizes(), response.body()]).then(([s, body]) => [url.pathname, s.responseBodySize, body.length]),
      );
    });
    await page.goto('/letter#setup=v1;practice-screen=bevy');
    await page.getByRole('dialog', { name: 'Set up Blue Eel for a learner' }).getByRole('button', { name: /^Save for / }).click();
    await slowPhone(page, true);
    const started = Date.now();
    await page.getByRole('button', { name: 'Start' }).click();
    await expect.poll(() => page.evaluate(() => (window as any).eelBevy?.state()), { timeout: 150_000 }).toBe('ready');
    const ms = Date.now() - started;
    const files = await Promise.all(sizes);
    expect(files.length, 'the Bevy build was fetched').toBeGreaterThan(0);
    const wire = files.reduce((sum, [, w]) => sum + w, 0);
    const raw = files.reduce((sum, [, , r]) => sum + r, 0);
    for (const [path, w, r] of files) measured(info, `${path}: ${(w / 1024).toFixed(0)} KB over the wire, ${(r / 1024).toFixed(0)} KB raw`);
    measured(info, `Bevy screen: ${(wire / 1024).toFixed(0)} KB over the wire, ${(raw / 1024).toFixed(0)} KB raw, against the 600 KB budget for a first visit (WEB-304, SPRK-013)`);
    measured(info, `Start to the Bevy screen ready on a slow phone (1.6 Mbps, 150 ms, 4x CPU): ${ms} ms`);
  });

  for (const rate of CPU_RATES) for (const screen of SCREENS) {
    test(`${screen}: time from the pen's move to its ink on screen, at ${rate}x CPU`, async ({ page }, info) => {
      test.setTimeout(180_000);
      await page.addInitScript(frameProbe);
      await practiceOn(page, screen);
      const box = (await page.locator('#eel-canvas').boundingBox())!;
      const lines = await strokes(page);
      // Every eighth point of each stroke, after its first, is watched.
      const targets = lines.flatMap((line) => line.filter((_, i) => i > 0 && i % 8 === 0));
      await page.evaluate(
        ({ targets, webgl }) => {
          const w = window as any;
          const canvas = document.getElementById('eel-canvas') as HTMLCanvasElement;
          const scale = canvas.width / canvas.getBoundingClientRect().width;
          const probe = document.createElement('canvas');
          probe.width = probe.height = 9;
          const g = probe.getContext('2d', { willReadFrequently: true })!;
          // Each target's region: its value in every frame it was sampled.
          w.__eelSeen = targets.map(() => [] as [number, number][]);
          w.__eelSample = (inScreenFrame: boolean) => {
            if (inScreenFrame !== webgl) return;
            const now = performance.now();
            targets.forEach((t: { x: number; y: number }, i: number) => {
              g.clearRect(0, 0, 9, 9);
              g.drawImage(canvas, t.x * scale - 4, t.y * scale - 4, 9, 9, 0, 0, 9, 9);
              const d = g.getImageData(0, 0, 9, 9).data;
              let sum = 0;
              for (let k = 0; k < d.length; k += 4) sum += d[k] + d[k + 1] + d[k + 2] + d[k + 3];
              w.__eelSeen[i].push([now, sum]);
            });
          };
          // When the pen reached each point, from the events (with their
          // coalesced moves) the page was given.
          w.__eelMoves = [] as [number, number, number][];
          const rect = canvas.getBoundingClientRect();
          window.addEventListener(
            'pointermove',
            (e) => {
              for (const c of e.getCoalescedEvents?.() ?? [e]) w.__eelMoves.push([c.clientX - rect.left, c.clientY - rect.top, c.timeStamp]);
            },
            { capture: true },
          );
        },
        { targets, webgl: screen === 'bevy' },
      );
      // A first frame for the baseline of every region.
      await page.waitForTimeout(500);
      await slowPhone(page, false, rate);
      await draw(page, box, lines);
      await page.waitForTimeout(1000);
      const { seen, moves } = await page.evaluate(() => ({
        seen: (window as any).__eelSeen as [number, number][][],
        moves: (window as any).__eelMoves as [number, number, number][],
      }));
      const latencies: number[] = [];
      targets.forEach((t, i) => {
        const reached = moves.find(([x, y]) => Math.hypot(x - t.x, y - t.y) < 1.5);
        if (!reached) return;
        const before = seen[i].filter(([at]) => at < reached[2]);
        if (before.length === 0) return;
        const baseline = before[before.length - 1][1];
        const inked = seen[i].find(([at, sum]) => at >= reached[2] && Math.abs(sum - baseline) > 81 * 30);
        if (inked) latencies.push(inked[0] - reached[2]);
      });
      expect(latencies.length, 'ink was seen at the points the pen reached').toBeGreaterThan(targets.length / 2);
      measured(
        info,
        `${screen} at ${rate}x CPU: pen move to ink, ${latencies.length} of ${targets.length} points: median ${quantile(latencies, 0.5).toFixed(0)} ms, 95th percentile ${quantile(latencies, 0.95).toFixed(0)} ms, worst ${Math.max(...latencies).toFixed(0)} ms`,
      );
    });

    test(`${screen}: frame rate and memory while drawing, at ${rate}x CPU`, async ({ page }, info) => {
      test.setTimeout(180_000);
      await page.addInitScript(frameProbe);
      await practiceOn(page, screen);
      const box = (await page.locator('#eel-canvas').boundingBox())!;
      const lines = await strokes(page);
      const cdp = await slowPhone(page, false, rate);
      await page.waitForTimeout(500);
      const from = await page.evaluate(() => performance.now());
      await draw(page, box, lines);
      const to = await page.evaluate(() => performance.now());
      const { pageFrames, screenFrames } = await page.evaluate(
        ({ from, to }) => ({
          pageFrames: ((window as any).__eelPageFrames as number[]).filter((t) => t >= from && t <= to),
          screenFrames: ((window as any).__eelScreenFrames as number[]).filter((t) => t >= from && t <= to),
        }),
        { from, to },
      );
      const seconds = (to - from) / 1000;
      const gaps = pageFrames.slice(1).map((t, i) => t - pageFrames[i]);
      const pointCount = lines.reduce((sum, line) => sum + line.length, 0);
      measured(
        info,
        `${screen} at ${rate}x CPU: the ${pointCount} pen moves took ${seconds.toFixed(1)} s to send (each waits for the page to take it in), ` +
          `the page ran ${(pageFrames.length / seconds).toFixed(0)} frames a second (95th percentile frame ${quantile(gaps, 0.95).toFixed(0)} ms, longest ${Math.max(...gaps).toFixed(0)} ms)` +
          (screen === 'bevy' ? `, and Bevy drew ${(screenFrames.length / seconds).toFixed(0)} frames a second` : ''),
      );
      await page.getByRole('button', { name: 'Done' }).click();
      await page.waitForTimeout(1000);
      await cdp.send('HeapProfiler.collectGarbage');
      const heap = (await cdp.send('Runtime.getHeapUsage')) as { usedSize: number };
      // Each wasm module's memory: a wasm-bindgen module's default export
      // answers with the running instance's exports once it has started.
      const wasm = await page.evaluate(async () => {
        const modules = [...document.querySelectorAll<HTMLScriptElement>('script[type=module]')].map((s) => s.src);
        if ((window as any).eelBevy?.state() === 'ready') modules.push(`${location.origin}/bevy/game.js`);
        const out: [string, number][] = [];
        for (const src of modules) {
          const module = await import(src);
          const exports = await module.default();
          out.push([new URL(src).pathname, exports.memory.buffer.byteLength]);
        }
        return out;
      });
      const mb = (bytes: number) => (bytes / 1024 / 1024).toFixed(1);
      measured(
        info,
        `${screen} at ${rate}x CPU: after a tracing, JavaScript heap ${mb(heap.usedSize)} MB; wasm memory ${wasm.map(([path, bytes]) => `${path} ${mb(bytes)} MB`).join(', ')} (the GPU's memory is not counted)`,
      );
    });
  }
});
