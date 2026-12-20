import {execFileSync} from 'node:child_process';
import {copyFile, mkdir, readFile, rename} from 'node:fs/promises';
import assert from 'node:assert/strict';

const [pkg] = JSON.parse(execFileSync('npm', ['pack','--json','--silent'], {encoding:'utf8'}));
const files = ['index.js','controls.js','pkg/lemma_charts.js','pkg/lemma_charts_bg.wasm'];
for (const path of [...files,'index.d.ts','LICENSE','README.md']) {
  assert.ok(pkg.files.some(file => file.path === path), 'Missing package file '+path);
}
assert.ok(WebAssembly.validate(await readFile('pkg/lemma_charts_bg.wasm')));
await mkdir('dist/pkg', {recursive:true});
for (const path of files) await copyFile(path, 'dist/'+path);
await copyFile('examples/index.html','dist/index.html');
await copyFile('docs/playground.png','dist/playground.png');
await rename(pkg.filename,'dist/lemma-charts.tgz');
