// Serves the static export in dist/exported the way Cloudflare Pages does,
// so the Playwright tests load exactly the files ../cloudflare deploys.
//
// Like Pages, a path in the export's `_redirects` file is redirected before
// any file is looked for. Otherwise a path is tried as a file, then with `.html`, then as a folder
// with `index.html`, and anything else gets the export's `404.html` with
// status 404 (Pages serves the nearest 404.html; the site has one, at the
// root). Usage: node e2e/serve.mjs [port]
import { createReadStream, readFileSync, statSync } from 'node:fs';
import { createServer } from 'node:http';
import { extname, join, normalize, resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..', 'dist', 'exported');
const port = Number(process.argv[2] ?? 8090);

const types = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript',
  '.wasm': 'application/wasm',
  '.css': 'text/css',
  '.json': 'application/json',
  '.svg': 'image/svg+xml',
  '.jpg': 'image/jpeg',
  '.webp': 'image/webp',
  '.ico': 'image/x-icon',
  '.ttf': 'font/ttf',
};

function isFile(path) {
  try {
    return statSync(path).isFile();
  } catch {
    return false;
  }
}

/** The file Pages would serve for a URL path, or undefined for a 404. */
function lookup(urlPath) {
  const path = join(root, normalize(decodeURIComponent(urlPath)));
  if (!path.startsWith(root)) return undefined;
  return [path, `${path}.html`, join(path, 'index.html')].find(isFile);
}

/**
 * The rules in the export's `_redirects`, by path: `from to [status]` lines,
 * 302 without a status. Only exact paths, all the site uses: a rule with a
 * splat or a placeholder stops the server rather than being ignored.
 */
function readRedirects() {
  const file = join(root, '_redirects');
  const rules = new Map();
  if (!isFile(file)) return rules;
  for (const line of readFileSync(file, 'utf8').split('\n')) {
    const rule = line.trim();
    if (!rule || rule.startsWith('#')) continue;
    const [from, to, status = '302'] = rule.split(/\s+/);
    if (/[*:]/.test(from)) throw new Error(`serve.mjs can't serve this _redirects rule: ${rule}`);
    rules.set(from, { to, status: Number(status) });
  }
  return rules;
}

const redirects = readRedirects();

createServer((req, res) => {
  const url = new URL(req.url ?? '/', 'http://localhost');
  const redirect = redirects.get(url.pathname);
  if (redirect) {
    // Pages passes the query string on.
    res.writeHead(redirect.status, { location: `${redirect.to}${url.search}` }).end();
    return;
  }
  const file = lookup(url.pathname);
  if (!file) {
    const notFound = join(root, '404.html');
    if (!isFile(notFound)) {
      res.writeHead(404, { 'content-type': 'text/plain' }).end('Not found');
      return;
    }
    res.writeHead(404, { 'content-type': types['.html'] });
    createReadStream(notFound).pipe(res);
    return;
  }
  res.writeHead(200, { 'content-type': types[extname(file)] ?? 'application/octet-stream' });
  createReadStream(file).pipe(res);
}).listen(port, () => console.log(`serving ${root} on http://localhost:${port}`));
