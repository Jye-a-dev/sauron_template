import { spawnSync } from 'node:child_process';
import path from 'node:path';
import { loadAndValidateEnv } from './env.mjs';

loadAndValidateEnv();

const tailwindBin = path.resolve('node_modules/@tailwindcss/cli/dist/index.mjs');
const cssInput = 'src/styles/main.css';
const cssOutput = 'src/styles/generated.css';

console.log('[build] Compiling minified Tailwind CSS v4...');
const cssResult = spawnSync(
  process.execPath,
  [tailwindBin, '-i', cssInput, '-o', cssOutput, '--minify'],
  { stdio: 'inherit' },
);
if (cssResult.status !== 0) {
  process.exit(cssResult.status ?? 1);
}

console.log('[build] Building Rust/Wasm bundle with Trunk (--release)...');
const trunkResult = spawnSync('trunk', ['build', '--release'], {
  stdio: 'inherit',
});
if (trunkResult.status !== 0) {
  process.exit(trunkResult.status ?? 1);
}

console.log('[build] Production bundle ready in dist/');
