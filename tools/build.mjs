// Build the WebAssembly file and its JavaScript glue into pkg/.
//
//   npm run build
//
// The Rust compiler writes the paths of source files into the file it
// builds, for its error messages. Those paths start with the home folder
// of the person who builds, so they hold that person's user name. This
// script tells the compiler to write short made-up folders in their place.
// tools/check-package.mjs then fails the build if a folder of this machine
// is still in the result.
import {spawnSync} from 'node:child_process';
import {existsSync} from 'node:fs';
import {homedir} from 'node:os';
import {join, resolve} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';

const root = resolve(fileURLToPath(new URL('..', import.meta.url)));

/** What wasm-pack is asked to do. The benchmark tool writes this into its results. */
export const WASM_PACK_ARGS = ['build', 'crates/chart-web', '--target', 'web', '--release', '--out-dir', '../../pkg', '--out-name', 'lemma_charts'];

/**
 * The folders of this machine that must not show up in the built file,
 * each with the made-up folder that takes its place. The widest folder
 * comes first: when two rules fit a path, the compiler uses the later one.
 */
export function localFolders() {
  const home = homedir();
  return [
    [home, '/home'],
    [process.env.RUSTUP_HOME || join(home, '.rustup'), '/rustup'],
    [process.env.CARGO_HOME || join(home, '.cargo'), '/cargo'],
    [root, '/lemma-charts']
  ];
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const flags = [
    ...(process.env.RUSTFLAGS ?? '').split(/\s+/).filter(Boolean),
    ...localFolders().map(([from, to]) => `--remap-path-prefix=${from}=${to}`)
  ];
  // This form of the setting keeps a folder name with a space in it whole.
  const env = {...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f')};
  delete env.RUSTFLAGS;
  const name = process.platform === 'win32' ? 'wasm-pack.cmd' : 'wasm-pack';
  const local = join(root, 'node_modules', '.bin', name);
  const result = spawnSync(existsSync(local) ? local : name, [...WASM_PACK_ARGS, ...process.argv.slice(2)],
    {cwd: root, env, stdio: 'inherit', shell: process.platform === 'win32'});
  if (result.error) throw result.error;
  process.exit(result.status ?? 1);
}
