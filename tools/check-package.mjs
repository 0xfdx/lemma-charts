// Runs after every build and before every pack. It checks the files in
// pkg/ that go into the npm package.
import { access, readFile, writeFile } from 'node:fs/promises';
import { localFolders } from './build.mjs';

const files = ['lemma_charts.js', 'lemma_charts_bg.wasm'];
for (const name of files) await access('pkg/' + name);

// wasm-pack ignores the entire output directory in Git. Override that
// nested rule for npm so local installs also receive the renderer.
await writeFile('pkg/.npmignore', '');

// The package is public. A folder of the machine that built it would give
// away the user name of the person who built it. tools/build.mjs keeps such
// folders out. A build made another way, for example with wasm-pack by
// hand, is stopped here.
for (const name of files) {
  const bytes = await readFile('pkg/' + name);
  for (const [folder] of localFolders()) {
    if (bytes.includes(folder)) {
      throw new Error(`pkg/${name} holds a folder of this machine: ${folder}\nBuild it with "npm run build". Do not publish this file.`);
    }
  }
}
