import { spawn, spawnSync } from 'node:child_process';
import path from 'node:path';
import { loadAndValidateEnv } from './env.mjs';

const env = loadAndValidateEnv();
const tailwindBin = path.resolve('node_modules/@tailwindcss/cli/dist/index.mjs');
const cssInput = 'src/styles/main.css';
const cssOutput = 'src/styles/generated.css';

console.log(`[dev] Compiling initial Tailwind CSS...`);
const initialCss = spawnSync(process.execPath, [tailwindBin, '-i', cssInput, '-o', cssOutput], {
  stdio: 'inherit',
});
if (initialCss.status !== 0) {
  process.exit(initialCss.status ?? 1);
}

console.log(`[dev] Starting Tailwind watch & Trunk server on http://0.0.0.0:${env.PORT}`);
const tailwindWatch = spawn(
  process.execPath,
  [tailwindBin, '-i', cssInput, '-o', cssOutput, '--watch'],
  { stdio: 'inherit' },
);

const trunkServe = spawn('trunk', ['serve', '--address', '0.0.0.0', '--port', String(env.PORT)], {
  stdio: 'inherit',
  env: {
    ...process.env,
    PORT: String(env.PORT),
  },
});

let shuttingDown = false;
function shutdown(code = 0) {
  if (shuttingDown) return;
  shuttingDown = true;
  if (!tailwindWatch.killed) tailwindWatch.kill('SIGTERM');
  if (!trunkServe.killed) trunkServe.kill('SIGTERM');
  process.exit(code);
}

process.on('SIGINT', () => shutdown(0));
process.on('SIGTERM', () => shutdown(0));

tailwindWatch.on('exit', (code) => {
  if (!shuttingDown) shutdown(code ?? 1);
});

trunkServe.on('exit', (code) => {
  if (!shuttingDown) shutdown(code ?? 1);
});
