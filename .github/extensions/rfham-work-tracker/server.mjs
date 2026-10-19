import http from 'node:http';
import { PAGE } from './ui.mjs';
import { StoreError } from './store.mjs';

const MAX_BODY = 1_000_000;

function readBody(req) {
  return new Promise((resolve, reject) => {
    let size = 0;
    const chunks = [];
    req.on('data', (c) => {
      size += c.length;
      if (size > MAX_BODY) {
        reject(new StoreError('invalid_input', 'request body too large'));
        req.destroy();
        return;
      }
      chunks.push(c);
    });
    req.on('end', () => {
      if (!chunks.length) return resolve({});
      try {
        resolve(JSON.parse(Buffer.concat(chunks).toString('utf8')));
      } catch {
        reject(new StoreError('invalid_input', 'body is not valid JSON'));
      }
    });
    req.on('error', reject);
  });
}

function send(res, status, body, type = 'application/json') {
  res.writeHead(status, { 'content-type': `${type}; charset=utf-8`, 'cache-control': 'no-store', 'x-content-type-options': 'nosniff' });
  res.end(type === 'application/json' ? JSON.stringify(body) : body);
}

export function startServer(store) {
  const server = http.createServer(async (req, res) => {
    try {
      const url = new URL(req.url, 'http://127.0.0.1');
      // Reject cross-site callers: a browser page elsewhere must not drive this local API.
      const origin = req.headers.origin;
      if (origin && new URL(origin).host !== req.headers.host) return send(res, 403, { error: 'forbidden' });

      if (req.method === 'GET' && url.pathname === '/') return send(res, 200, PAGE, 'text/html');
      if (req.method === 'GET' && url.pathname === '/api/board') return send(res, 200, store.snapshot());
      if (req.method === 'POST' && url.pathname === '/api/tasks') return send(res, 201, await store.add(await readBody(req)));
      const m = url.pathname.match(/^\/api\/tasks\/([^/]+)$/);
      if (m && req.method === 'PATCH') return send(res, 200, await store.update(decodeURIComponent(m[1]), await readBody(req)));
      if (m && req.method === 'DELETE') return send(res, 200, await store.remove(decodeURIComponent(m[1])));
      send(res, 404, { error: 'not found' });
    } catch (e) {
      const known = e instanceof StoreError;
      send(res, known ? (e.code === 'not_found' ? 404 : e.code.startsWith('storage_') ? 500 : 400) : 500, { error: known ? e.message : 'internal error' });
    }
  });
  return new Promise((resolve, reject) => {
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => resolve({ server, url: `http://127.0.0.1:${server.address().port}/` }));
  });
}
