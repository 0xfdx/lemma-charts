// Check that every link, picture, style sheet and script of the built site
// points at something that is there.
//
//   node tools/check-links.mjs              check dist/
//   node tools/check-links.mjs --external   also ask each outside address if it answers
//
// The site lives under /lemma-charts/ on GitHub Pages. A link that starts
// with that path is looked up from the top of dist/.
import {readdir, readFile, stat} from 'node:fs/promises';
import {dirname, extname, join, relative, resolve} from 'node:path';
import {pathToFileURL} from 'node:url';

const BASE = '/lemma-charts/';

async function walk(dir) {
  const out = [];
  for (const entry of await readdir(dir, {withFileTypes: true})) {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) out.push(...await walk(path));
    else out.push(path);
  }
  return out;
}

const exists = path => stat(path).then(() => true, () => false);

export async function checkLinks(root, {external = false} = {}) {
  root = resolve(root);
  const files = await walk(root);
  const problems = [], outside = new Map(), ids = new Map();
  const idsOf = async file => {
    if (!ids.has(file)) {
      const html = await readFile(file, 'utf8');
      ids.set(file, new Set([...html.matchAll(/\sid="([^"]+)"/g)].map(match => match[1])));
    }
    return ids.get(file);
  };
  /** Find the file a link points at. A folder means its index.html. */
  async function target(from, link) {
    const path = decodeURIComponent(link.split('#')[0].split('?')[0]);
    let file = path === '' ? from
      : path.startsWith(BASE) ? join(root, path.slice(BASE.length))
      : path.startsWith('/') ? null
      : resolve(dirname(from), path);
    if (!file || !file.startsWith(root)) return null;
    if (await exists(file) && (await stat(file)).isDirectory()) file = join(file, 'index.html');
    return await exists(file) ? file : null;
  }
  for (const file of files) {
    const type = extname(file);
    if (type !== '.html' && type !== '.js') continue;
    const text = await readFile(file, 'utf8');
    const name = relative(root, file);
    const links = [];
    if (type === '.html') {
      for (const match of text.matchAll(/<(?:a|link|script|img|source)\b[^>]*?\s(?:href|src)="([^"]*)"/g)) links.push(match[1]);
      for (const match of text.matchAll(/\bsrcset="([^"]*)"/g)) links.push(...match[1].split(',').map(part => part.trim().split(/\s+/)[0]));
    }
    // Imports inside scripts: a wrong path here is a 404 in the browser.
    const scripts = type === '.js' ? [text] : [...text.matchAll(/<script\b[^>]*type="module"[^>]*>([\s\S]*?)<\/script>/g)].map(match => match[1]);
    for (const script of scripts) {
      for (const match of script.matchAll(/(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)['"](\.{1,2}\/[^'"]+)['"]/g)) links.push(match[1]);
    }
    for (const link of links) {
      if (!link || /^(mailto:|data:|javascript:|blob:)/.test(link)) continue;
      if (/^https?:\/\//.test(link)) {
        if (!outside.has(link)) outside.set(link, name);
        continue;
      }
      const found = await target(file, link);
      if (!found) {
        problems.push(`${name}: nothing at "${link}"`);
        continue;
      }
      const hash = link.includes('#') ? decodeURIComponent(link.split('#')[1]) : '';
      if (hash && extname(found) === '.html' && !(await idsOf(found)).has(hash)) {
        problems.push(`${name}: "${link}" points at a part that is not on the page`);
      }
    }
  }
  if (external) {
    for (const [link, name] of outside) {
      try {
        let response = await fetch(link, {method: 'HEAD', redirect: 'follow', signal: AbortSignal.timeout(20_000)});
        // Some servers do not answer HEAD. Ask again the normal way.
        if (response.status >= 400) response = await fetch(link, {redirect: 'follow', signal: AbortSignal.timeout(20_000)});
        if (response.status >= 400) problems.push(`${name}: ${link} answered ${response.status}`);
      } catch (error) {
        problems.push(`${name}: ${link} did not answer (${error.message})`);
      }
    }
  }
  return {problems, files: files.length, outside: outside.size};
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const args = process.argv.slice(2);
  const dir = args.find(arg => !arg.startsWith('--')) ?? 'dist';
  const result = await checkLinks(dir, {external: args.includes('--external')});
  for (const problem of result.problems) console.error('broken:', problem);
  if (result.problems.length) {
    console.error(`${result.problems.length} broken links in ${dir}`);
    process.exit(1);
  }
  console.log(`Links are fine: ${result.files} files in ${dir}, ${result.outside} outside addresses${args.includes('--external') ? ' checked' : ' not asked (use --external)'}`);
}
