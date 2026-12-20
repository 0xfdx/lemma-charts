import { access, writeFile } from 'node:fs/promises';

// wasm-pack ignores the entire output directory in Git. Override that
// nested rule for npm so local installs also receive the renderer.
for (const name of ['lemma_charts.js','lemma_charts_bg.wasm']) await access('pkg/'+name);
await writeFile('pkg/.npmignore','');
