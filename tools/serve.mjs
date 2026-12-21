// The local web server for development and for the browser tests.
//
// It serves the same addresses as the built site, but straight from the
// source files, so there is no build step between an edit and a reload:
//
//   /                  the home page of the website
//   /playground/       the playground (examples/index.html)
//   /docs/ and others  the pages from site/pages
//   /index.js, /pkg/   the library itself
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {extname} from 'node:path';
import {pathToFileURL} from 'node:url';
import {buildSite, COPIES} from '../site/build.mjs';

const TYPES = {'.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript',
  '.css': 'text/css', '.json': 'application/json', '.wasm': 'application/wasm', '.svg': 'image/svg+xml',
  '.png': 'image/png', '.webp': 'image/webp', '.mp4': 'video/mp4', '.webm': 'video/webm',
  '.xml': 'application/xml', '.ico': 'image/x-icon', '.woff2': 'font/woff2', '.txt': 'text/plain; charset=utf-8'};
// Files that sit at another place in the repository than on the site.
const FILES = new Map([
  ['/index.js', 'index.js'],
  ['/controls.js', 'controls.js'],
  ['/pkg/lemma_charts.js', 'pkg/lemma_charts.js'],
  ['/pkg/lemma_charts_bg.wasm', 'pkg/lemma_charts_bg.wasm'],
  ...Object.entries(COPIES).map(([to, from]) => ['/' + to, from])
]);

export function serve(port = 0) {
  const server = createServer(async (req, res) => {
    let path = decodeURIComponent(req.url.split('?')[0]);
    if (path.endsWith('/')) path += 'index.html';
    const send = (body, type = TYPES[extname(path)] ?? 'application/octet-stream') =>
      res.writeHead(200, {'content-type': type, 'cache-control': 'no-store'}).end(body);
    try {
      const file = FILES.get(path) ?? (path.startsWith('/assets/') && !path.includes('..') ? 'site' + path : null);
      if (file) return send(await readFile(new URL('../' + file, import.meta.url)));
      // Everything else is a page. The pages are built again on each request.
      const page = (await buildSite()).get(path.slice(1));
      if (page == null) throw new Error('not found');
      send(page);
    } catch (error) {
      if (error.message !== 'not found' && error.code !== 'ENOENT') console.error(path, error.message);
      res.writeHead(404, {'content-type': 'text/plain'}).end('Not found');
    }
  });
  return server.listen(port, '127.0.0.1', () => console.log('http://127.0.0.1:' + server.address().port));
}
if (import.meta.url === pathToFileURL(process.argv[1]).href) serve(Number(process.env.PORT ?? 4178));
