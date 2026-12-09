// Builds tabstage-tui and copies it where Tauri expects the sidecar:
// src-tauri/binaries/tabstage-tui-<target triple>.
// Tauri sets TAURI_ENV_DEBUG and TAURI_ENV_TARGET_TRIPLE for its before-commands;
// `--release` / `--debug` override the profile when run by hand.
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const exe = process.platform === 'win32' ? '.exe' : '';

const hostTriple = execFileSync('rustc', ['-vV'], { encoding: 'utf8' })
  .split('\n')
  .find((line) => line.startsWith('host:'))
  ?.slice('host:'.length)
  .trim();
if (!hostTriple) throw new Error('could not read the host triple from `rustc -vV`');

const triple = process.env.TAURI_ENV_TARGET_TRIPLE || hostTriple;
const release = process.argv.includes('--release')
  ? true
  : process.argv.includes('--debug')
    ? false
    : process.env.TAURI_ENV_DEBUG !== 'true' && process.env.TAURI_ENV_DEBUG !== '1';
const profile = release ? 'release' : 'debug';

const args = ['build', '-p', 'tabstage-tui', ...(release ? ['--release'] : [])];
if (triple !== hostTriple) args.push('--target', triple);
execFileSync('cargo', args, { cwd: root, stdio: 'inherit' });

const targetDir = process.env.CARGO_TARGET_DIR || join(root, 'target');
const built = join(targetDir, ...(triple !== hostTriple ? [triple] : []), profile, `tabstage-tui${exe}`);
const outDir = join(root, 'src-tauri', 'binaries');
mkdirSync(outDir, { recursive: true });
const dest = join(outDir, `tabstage-tui-${triple}${exe}`);
copyFileSync(built, dest);
console.log(`sidecar: ${dest} (${profile})`);
