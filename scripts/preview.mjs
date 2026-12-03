import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { loadAndValidateEnv } from './env.mjs';

const env = loadAndValidateEnv();
const distDir = path.resolve('dist');

if (!fs.existsSync(distDir)) {
  console.error('[preview] dist/ directory not found. Run `npm run build` first.');
  process.exit(1);
}

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.ico': 'image/x-icon',
};

const server = http.createServer((req, res) => {
  const reqUrl = new URL(req.url ?? '/', `http://${req.headers.host ?? 'localhost'}`);
  let relativePath = decodeURIComponent(reqUrl.pathname).replace(/^\/+/, '');
  if (!relativePath) relativePath = 'index.html';

  let filePath = path.resolve(distDir, relativePath);
  if (!filePath.startsWith(distDir)) {
    res.writeHead(403);
    res.end('Forbidden');
    return;
  }

  if (!fs.existsSync(filePath) || fs.statSync(filePath).isDirectory()) {
    filePath = path.join(distDir, 'index.html');
  }

  const ext = path.extname(filePath).toLowerCase();
  const contentType = MIME_TYPES[ext] ?? 'application/octet-stream';

  res.writeHead(200, { 'Content-Type': contentType });
  fs.createReadStream(filePath).pipe(res);
});

server.listen(env.PORT, '0.0.0.0', () => {
  console.log(`[preview] Serving dist/ on http://0.0.0.0:${env.PORT}`);
});
