import { readFileSync } from 'node:fs';
import { join } from 'node:path';

/**
 * The headers Cloudflare Pages sends with every page: the `/*` rule of
 * public/_headers, by lower-case name. The dev server doesn't send them, so
 * a test that needs the page to run as deployed adds them to its answer.
 */
export function pagesHeaders(): Record<string, string> {
  const lines = readFileSync(join(__dirname, '..', 'public', '_headers'), 'utf8').split('\n');
  const headers: Record<string, string> = {};
  for (const line of lines.slice(lines.indexOf('/*') + 1)) {
    const header = /^\s+([\w-]+):\s*(.+)$/.exec(line);
    if (!header) break;
    headers[header[1].toLowerCase()] = header[2].trim();
  }
  return headers;
}
