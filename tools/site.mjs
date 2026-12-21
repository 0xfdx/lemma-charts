// Build the static site and the package file into dist/.
//
// 1. Pack the library with npm and check that the needed files are in it.
// 2. Check that the lists and the API page have not fallen behind the code.
// 3. Write the pages, the library and the pictures to dist/.
// 4. Check every link of the result.
import {execFileSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {copyFile, cp, mkdir, readFile, rename, rm, writeFile} from 'node:fs/promises';
import {homedir} from 'node:os';
import {dirname, join} from 'node:path';
import assert from 'node:assert/strict';
import {gzipSync} from 'node:zlib';
import {buildSite, COPIES} from '../site/build.mjs';
import {checkLinks} from './check-links.mjs';

// ---- 1. The package ----
const [pkg] = JSON.parse(execFileSync('npm', ['pack', '--json', '--silent'], {encoding: 'utf8'}));
const library = ['index.js', 'controls.js', 'pkg/lemma_charts.js', 'pkg/lemma_charts_bg.wasm'];
for (const path of [...library, 'index.d.ts', 'LICENSE', 'NOTICE', 'README.md']) {
  assert.ok(pkg.files.some(file => file.path === path), 'Missing package file ' + path);
}
// Nothing from the website, the examples or the benchmark may ride along.
for (const file of pkg.files) {
  assert.ok(!/^(site|examples|benchmarks|docs|tests|tools|crates)\//.test(file.path), 'Not for the package: ' + file.path);
}
const wasm = await readFile('pkg/lemma_charts_bg.wasm');
assert.ok(WebAssembly.validate(wasm));
// The WebAssembly file is what a browser waits for. It was 1,570 kB with gzip
// once, mostly from code the chart did not need. This stops it from growing
// back without anyone seeing it. If the growth is wanted, raise the limit
// here and say why in the commit.
const WASM_LIMIT_KB = 650;
const wasmKb = Math.round(gzipSync(wasm).length / 1024);
assert.ok(wasmKb <= WASM_LIMIT_KB,
  `pkg/lemma_charts_bg.wasm is ${wasmKb} kB with gzip. The limit is ${WASM_LIMIT_KB} kB. Run "node tools/size-report.mjs" and look at what grew.`);

// ---- 2. Nothing has fallen behind ----
// The same version number must be in package.json and in Cargo.toml, and the
// changelog must have a part for it.
{
  const version = JSON.parse(await readFile('package.json', 'utf8')).version;
  const crates = (await readFile('Cargo.toml', 'utf8')).match(/^version = "(.+)"$/m)?.[1];
  assert.equal(crates, version, `package.json says version ${version} and Cargo.toml says ${crates}`);
  assert.ok((await readFile('CHANGELOG.md', 'utf8')).split('\n').some(line => line === '## ' + version || line.startsWith(`## ${version} `)),
    `CHANGELOG.md has no part "## ${version}"`);
}
// The lists of tools and indicators come from the engine. When Rust is
// installed, make them again and compare with the saved file.
const cargo = [process.env.CARGO, 'cargo', join(homedir(), '.cargo', 'bin', 'cargo')].find(path => {
  if (!path) return false;
  try { execFileSync(path, ['--version'], {stdio: 'ignore'}); return true; } catch { return false; }
});
if (cargo) {
  const fresh = execFileSync(cargo, ['run', '--locked', '-q', '-p', 'lemma-chart-core', '--example', 'catalog'], {encoding: 'utf8'});
  assert.equal(await readFile('site/data/catalog.json', 'utf8'), fresh,
    'site/data/catalog.json is out of date. Run: npm run catalog');
} else {
  console.warn('cargo not found: the lists of tools and indicators were not checked against the engine.');
}
// Every option and every method in index.d.ts must be on the API page.
const types = await readFile('index.d.ts', 'utf8'), api = await readFile('site/pages/api.md', 'utf8');
for (const block of ['Options', 'Chart']) {
  const body = types.match(new RegExp(`export interface ${block} \\{([\\s\\S]*?)\\n\\}`))[1];
  for (const [, name] of body.matchAll(/^\s+(?:readonly\s+)?([a-zA-Z]+)[?(:]/gm)) {
    assert.ok(api.includes('`' + name), `The API page (site/pages/api.md) does not describe ${block}.${name}`);
  }
}

// ---- 3. Write dist/ ----
await rm('dist', {recursive: true, force: true});
await mkdir('dist/pkg', {recursive: true});
for (const path of library) await copyFile(path, 'dist/' + path);
for (const [path, text] of await buildSite()) {
  await mkdir(dirname('dist/' + path), {recursive: true});
  await writeFile('dist/' + path, text);
}
await cp('site/assets', 'dist/assets', {recursive: true});
for (const [to, from] of Object.entries(COPIES)) {
  if (!existsSync(from)) continue;
  await mkdir(dirname('dist/' + to), {recursive: true});
  await copyFile(from, 'dist/' + to);
}
await rename(pkg.filename, 'dist/lemma-charts.tgz');

// ---- 4. Links ----
const links = await checkLinks('dist');
for (const problem of links.problems) console.error('broken:', problem);
assert.equal(links.problems.length, 0, 'The site has broken links');
console.log(`Site built: ${links.files} files in dist/, package ${Math.round(pkg.size / 1024)} kB`);
