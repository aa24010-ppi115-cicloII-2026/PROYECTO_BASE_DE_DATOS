import { createServer, request as upstreamRequest } from 'node:http';
import { stat, readFile } from 'node:fs/promises';
import { resolve, sep, extname } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';

const root = resolve(fileURLToPath(new URL('./dist/', import.meta.url)));
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.png': 'image/png', '.ttf': 'font/ttf' };

export function makeServer(apiBase = 'http://127.0.0.1:3010') {
  const target = new URL(apiBase);
  if (target.protocol !== 'http:' || !['127.0.0.1', 'localhost', 'api'].includes(target.hostname) || target.username || target.password || target.pathname !== '/' || target.search || target.hash) {
    throw new Error('API_BASE_URL debe apuntar a una API HTTP local, sin credenciales ni ruta.');
  }
  return createServer(async (req, res) => {
    res.setHeader('X-Content-Type-Options', 'nosniff');
    res.setHeader('Referrer-Policy', 'same-origin');
    res.setHeader('Content-Security-Policy', "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'");
    res.setHeader('Cache-Control', 'no-store');
    const url = req.url || '/';
    if (url.startsWith('/api/') || url === '/health') {
      const headers = {};
      for (const name of ['content-type', 'authorization']) if (req.headers[name]) headers[name] = req.headers[name];
      const upstream = upstreamRequest(target, { method: req.method, path: url, headers }, (reply) => {
        res.statusCode = reply.statusCode || 502;
        for (const name of ['content-type', 'location', 'retry-after']) if (reply.headers[name]) res.setHeader(name, reply.headers[name]);
        reply.on('error', () => res.destroy());
        reply.pipe(res);
      });
      upstream.setTimeout(20000, () => upstream.destroy(new Error('Tiempo agotado')));
      upstream.on('error', () => {
        if (res.headersSent) return res.destroy();
        res.writeHead(503, { 'Content-Type': 'application/json' });
        res.end(JSON.stringify({ error: { codigo: 'api_no_disponible', mensaje: 'No se pudo conectar con la API local. Revisa que esté encendida.' } }));
      });
      req.on('aborted', () => upstream.destroy());
      req.pipe(upstream);
      return;
    }
    if (!['GET', 'HEAD'].includes(req.method || '')) { res.writeHead(405); res.end(); return; }
    try {
      const pathname = decodeURIComponent(url.split('?')[0]);
      const filename = resolve(root, '.' + (pathname === '/' ? '/index.html' : pathname));
      if (!filename.startsWith(root + sep) || !types[extname(filename)] || !pathname.startsWith('/assets/') && pathname !== '/' && pathname !== '/index.html') {
        res.writeHead(404); res.end('Archivo no encontrado.'); return;
      }
      const info = await stat(filename);
      if (!info.isFile()) throw new Error('Archivo no encontrado');
      res.setHeader('Content-Type', types[extname(filename)]);
      res.end(req.method === 'HEAD' ? undefined : await readFile(filename));
    } catch {
      res.writeHead(404); res.end('Archivo no encontrado.');
    }
  });
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const port = Number(process.env.FRONTEND_PORT || 4173);
  if (!Number.isInteger(port) || port < 1 || port > 65535) throw new Error('FRONTEND_PORT inválido.');
  const server = makeServer(process.env.API_BASE_URL);
  server.on('error', (error) => { console.error('No se pudo iniciar la web:', error.message); process.exitCode = 1; });
  const host = process.env.FRONTEND_HOST || '127.0.0.1';
  if (!['127.0.0.1', '0.0.0.0'].includes(host)) throw new Error('FRONTEND_HOST inválido.');
  server.listen(port, host, () => console.log(`Ferretería El Progreso: http://127.0.0.1:${port}`));
}
