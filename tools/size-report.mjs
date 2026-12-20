// Print how big the package is: the packed file, and each file a browser
// downloads, as it is and as a server sends it (gzip or brotli).
//
//   node tools/size-report.mjs            a Markdown table
//   node tools/size-report.mjs --json     the same numbers as JSON
import {readFile, stat} from 'node:fs/promises';
import {existsSync} from 'node:fs';
import {brotliCompressSync, gzipSync, constants} from 'node:zlib';
import {createHash} from 'node:crypto';
import {pathToFileURL} from 'node:url';

const FILES = ['index.js', 'controls.js', 'pkg/lemma_charts.js', 'pkg/lemma_charts_bg.wasm'];

export async function sizes() {
  const rows = [];
  for (const path of FILES) {
    const body = await readFile(path);
    rows.push({file: path, raw: body.length, gzip: gzipSync(body, {level: 9}).length,
      brotli: brotliCompressSync(body, {params: {[constants.BROTLI_PARAM_QUALITY]: 11}}).length});
  }
  const total = rows.reduce((sum, row) => ({raw: sum.raw + row.raw, gzip: sum.gzip + row.gzip, brotli: sum.brotli + row.brotli}),
    {raw: 0, gzip: 0, brotli: 0});
  const tarball = 'dist/lemma-charts.tgz';
  const packed = existsSync(tarball)
    ? {file: tarball, bytes: (await stat(tarball)).size, sha256: createHash('sha256').update(await readFile(tarball)).digest('hex')}
    : null;
  return {rows, total, packed};
}

const kb = bytes => (bytes / 1024).toFixed(1) + ' kB';

export function table({rows, total, packed}) {
  const lines = ['| File | As it is | gzip | brotli |', '| --- | ---: | ---: | ---: |'];
  for (const row of [...rows, {file: '**All four files**', ...total}]) {
    lines.push(`| ${row.file.startsWith('*') ? row.file : '`' + row.file + '`'} | ${kb(row.raw)} | ${kb(row.gzip)} | ${kb(row.brotli)} |`);
  }
  if (packed) lines.push('', `The packed file \`${packed.file}\` is ${kb(packed.bytes)}.`, '', `SHA-256: \`${packed.sha256}\``);
  return lines.join('\n');
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const report = await sizes();
  console.log(process.argv.includes('--json') ? JSON.stringify(report, null, 2) : table(report));
}
