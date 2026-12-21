// Print release notes for the next version, from CHANGELOG.md and the
// size report. This tool publishes nothing. The text is for a person to read
// and to paste into a GitHub release.
//
//   node tools/release-notes.mjs              notes for the "Unreleased" part
//   node tools/release-notes.mjs 0.2.0        notes for the part "## 0.2.0"
import {readFile} from 'node:fs/promises';
import {sizes, table} from './size-report.mjs';

const wanted = process.argv[2] ?? 'Unreleased';
const changelog = await readFile('CHANGELOG.md', 'utf8');
const manifest = JSON.parse(await readFile('package.json', 'utf8'));
// The part of the changelog from the wanted heading to the next "## " heading.
const start = changelog.split('\n').findIndex(line => line.startsWith('## ' + wanted));
if (start < 0) throw new Error(`CHANGELOG.md has no part "## ${wanted}"`);
const rest = changelog.split('\n').slice(start + 1);
const end = rest.findIndex(line => line.startsWith('## '));
const part = rest.slice(0, end < 0 ? undefined : end).join('\n').trim();
const version = wanted === 'Unreleased' ? manifest.version + ' (not released)' : wanted;
// A released version is installed from the npm registry. What is not released yet is only in the file on GitHub Pages.
const released = wanted !== 'Unreleased';
const install = released ? `npm install lemma-charts@${wanted.split(' ')[0]}` : 'npm install https://0xfdx.github.io/lemma-charts/lemma-charts.tgz';
const installNote = released ? 'You do not need Rust. The WebAssembly file is already built.' : 'These changes are not in a release yet. The address above follows the `main` branch.';
const breaking = part.match(/### Breaking\n([\s\S]*?)(?=\n### |$)/)?.[1].trim();

console.log(`## Lemma Charts ${version}

### Install

\`\`\`sh
${install}
\`\`\`

${installNote}

### Changes

${part ? part.replace(/^### /gm, '#### ') : 'No changes are written down yet.'}

### Breaking changes

${breaking || 'None.'}

### Sizes

${table(await sizes())}

### Checks

Built once and tested as the packed file: native tests, browser tests on desktop and touch, and an install in an empty project with plain HTML and with a bundler.`);
