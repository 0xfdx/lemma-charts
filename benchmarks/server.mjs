// A small web server for the benchmark pages. It sends files the way
// GitHub Pages does: gzip for text and WebAssembly, and a short cache time.
import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {createHash} from 'node:crypto';
import {gzipSync} from 'node:zlib';
import {fileURLToPath, pathToFileURL} from 'node:url';
import {extname, join, normalize, sep} from 'node:path';

const here = fileURLToPath(new URL('.', import.meta.url));
const root = join(here, '..');
const TYPES = {'.html': 'text/html; charset=utf-8', '.js': 'text/javascript', '.mjs': 'text/javascript',
  '.json': 'application/json', '.wasm': 'application/wasm', '.css': 'text/css', '.png': 'image/png',
  '.svg': 'image/svg+xml'};
// Where each first part of a URL path is read from.
const MOUNTS = [
  ['/lemma/pkg/', join(root, 'pkg')],
  ['/lemma/', root, ['index.js', 'controls.js']],
  ['/vendor/', join(here, 'node_modules')],
  ['/results/', join(root, 'docs', 'benchmarks')],
  ['/', here]
];

function resolve(path) {
  for (const [prefix, folder, only] of MOUNTS) {
    if (!path.startsWith(prefix)) continue;
    const rest = normalize(path.slice(prefix.length));
    if (rest.startsWith('..') || (only && !only.includes(rest))) return null;
    return join(folder, rest);
  }
  return null;
}

/** Start the server. `port` 0 picks a free port. */
export function serve(port = 0) {
  const cache = new Map();
  const server = createServer(async (req, res) => {
    let path = decodeURIComponent(req.url.split('?')[0]);
    if (path.endsWith('/')) path += 'index.html';
    const file = resolve(path);
    try {
      if (!file || !file.startsWith(root + sep)) throw new Error('outside');
      let entry = cache.get(file);
      if (!entry) {
        const body = await readFile(file);
        const type = TYPES[extname(file)] ?? 'application/octet-stream';
        const zip = /text|javascript|json|wasm|svg/.test(type) ? gzipSync(body, {level: 6}) : null;
        entry = {body, zip, type, etag: '"' + createHash('sha1').update(body).digest('hex').slice(0, 16) + '"'};
        cache.set(file, entry);
      }
      const headers = {'content-type': entry.type, 'cache-control': 'max-age=600', etag: entry.etag,
        // These two let the page ask the browser for exact memory numbers.
        'cross-origin-opener-policy': 'same-origin', 'cross-origin-embedder-policy': 'require-corp'};
      if (req.headers['if-none-match'] === entry.etag) return res.writeHead(304, headers).end();
      const gzip = entry.zip && /\bgzip\b/.test(req.headers['accept-encoding'] ?? '');
      if (gzip) headers['content-encoding'] = 'gzip';
      const body = gzip ? entry.zip : entry.body;
      headers['content-length'] = body.length;
      res.writeHead(200, headers).end(body);
    } catch {
      res.writeHead(404).end('Not found');
    }
  });
  return new Promise(done => server.listen(port, '127.0.0.1', () => done(server)));
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const server = await serve(Number(process.env.PORT ?? 4179));
  console.log('Benchmark page: http://127.0.0.1:' + server.address().port + '/page/');
}
