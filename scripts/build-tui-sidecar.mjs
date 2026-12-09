// Builds tabstage-tui and copies it where Tauri expects the sidecar:
// src-tauri/binaries/tabstage-tui-<target triple>.
// Tauri sets TAURI_ENV_DEBUG and TAURI_ENV_TARGET_TRIPLE for its before-commands;
// `--release` / `--debug` and `--target <triple>` override them when run by hand.
// `universal-apple-darwin` builds both macOS architectures and joins them with lipo.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const exe = process.platform === 'win32' ? '.exe' : '';
const UNIVERSAL = 'universal-apple-darwin';
const MAC_TRIPLES = ['aarch64-apple-darwin', 'x86_64-apple-darwin'];

const hostTriple = execFileSync('rustc', ['-vV'], { encoding: 'utf8' })
  .split('\n')
  .find((line) => line.startsWith('host:'))
  ?.slice('host:'.length)
  .trim();
if (!hostTriple) throw new Error('could not read the host triple from `rustc -vV`');

const flag = process.argv.indexOf('--target');
const triple = (flag >= 0 ? process.argv[flag + 1] : undefined) || process.env.TAURI_ENV_TARGET_TRIPLE || hostTriple;
const release = process.argv.includes('--release')
  ? true
  : process.argv.includes('--debug')
    ? false
    : process.env.TAURI_ENV_DEBUG !== 'true' && process.env.TAURI_ENV_DEBUG !== '1';
const profile = release ? 'release' : 'debug';

const targetDir = process.env.CARGO_TARGET_DIR || join(root, 'target');
const outDir = join(root, 'src-tauri', 'binaries');
mkdirSync(outDir, { recursive: true });

/** Builds for one concrete triple and returns the path of the binary. */
function build(target) {
  const args = ['build', '-p', 'tabstage-tui', ...(release ? ['--release'] : [])];
  if (target !== hostTriple) args.push('--target', target);
  execFileSync('cargo', args, { cwd: root, stdio: 'inherit' });
  return join(targetDir, ...(target !== hostTriple ? [target] : []), profile, `tabstage-tui${exe}`);
}

function install(source, target) {
  const dest = join(outDir, `tabstage-tui-${target}${exe}`);
  copyFileSync(source, dest);
  console.log(`sidecar: ${dest} (${profile})`);
  return dest;
}

if (triple === UNIVERSAL) {
  // Tauri also looks for each architecture's own sidecar while it builds them.
  const parts = MAC_TRIPLES.map((target) => install(build(target), target));
  const dest = join(outDir, `tabstage-tui-${UNIVERSAL}`);
  execFileSync('lipo', ['-create', '-output', dest, ...parts], { stdio: 'inherit' });
  console.log(`sidecar: ${dest} (${profile}, universal)`);
} else {
  install(build(triple), triple);
}
